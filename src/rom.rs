//! This module reads the game file and the RGBDS symbol file.
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
use vibe_emu_core::{
    debug::Region,
    gameboy::{BankMatch, Breakpoint},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbol {
    pub bank: u16,
    pub address: u16,
}

impl Symbol {
    pub fn breakpoint(self) -> Result<Breakpoint> {
        ensure!(
            matches!(
                (self.bank, self.address),
                (0, 0..=0x3fff) | (1.., 0x4000..=0x7fff)
            ),
            "invalid ROM symbol {self:?}"
        );
        Ok(Breakpoint {
            address: self.address,
            bank: BankMatch::Rom(self.bank),
        })
    }

    pub(crate) fn ram(self) -> Result<(Region, usize)> {
        let offset = usize::from(self.address & 0x0fff);
        match (self.bank, self.address) {
            (0..=255, 0xa000..=0xbfff) => Ok((
                Region::CartridgeRam(self.bank as u8),
                usize::from(self.address - 0xa000),
            )),
            (0, 0xc000..=0xcfff) => Ok((Region::WorkRam(0), offset)),
            (1..=7, 0xd000..=0xdfff) => Ok((Region::WorkRam(self.bank as u8), offset)),
            (0, 0xff80..=0xfffe) => Ok((Region::HighRam, usize::from(self.address - 0xff80))),
            _ => bail!("expected SRAM, WRAM or HRAM, got {self:?}"),
        }
    }
}

fn parse_symbols(input: &str) -> Result<HashMap<String, Symbol>> {
    let mut symbols = HashMap::new();
    for (i, raw) in input.lines().enumerate() {
        let line = raw.split(';').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let invalid = || format!("invalid .sym line {}: {line}", i + 1);
        let value = words.next().unwrap();
        let name = words.next().with_context(invalid)?;
        let Some((b, a)) = value.split_once(':') else {
            // An exported constant has a value and a name. It has no memory address.
            u32::from_str_radix(value, 16).with_context(invalid)?;
            continue;
        };
        let symbol = Symbol {
            bank: u16::from_str_radix(b, 16).with_context(invalid)?,
            address: u16::from_str_radix(a, 16).with_context(invalid)?,
        };
        if let Some(prev) = symbols.insert(name.to_string(), symbol) {
            ensure!(
                prev == symbol,
                "conflicting symbol {name} on line {}",
                i + 1
            );
        }
    }
    ensure!(!symbols.is_empty(), "empty RGBDS symbol table");
    Ok(symbols)
}

/// Each emulator reads the same game data. The test software does not open a save file.
pub struct Rom {
    source: PathBuf,
    pub(crate) bytes: Vec<u8>,
    // Both reference builds predate CSE’s six one-byte effort values.
    pub(crate) stat_exp: bool,
    // Original Crystal stores one-byte IDs directly. CSE uses per-save tables.
    pub(crate) crystal: Option<crate::crystal::Items>,
    symbols: HashMap<String, Symbol>,
    labels: BTreeMap<(u16, u16), String>,
}

impl Rom {
    pub fn configured(profile: &'static str) -> Result<Arc<Self>> {
        static INPUT: OnceLock<Result<(String, Arc<Rom>), String>> = OnceLock::new();
        let (loaded, rom) = INPUT
            .get_or_init(|| {
                Self::open(profile)
                    .map(|rom| (profile.into(), Arc::new(rom)))
                    .map_err(|err| format!("{err:#}"))
            })
            .as_ref()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        ensure!(loaded == profile, "one profile per integration test binary");
        Ok(rom.clone())
    }

    fn open(profile: &str) -> Result<Self> {
        // Only the explicit reference build can select a historical game.
        // Original Crystal has no conversion tables. Compare those with PC16.
        let profile = if profile == "core" && cfg!(feature = "crystal-reference") {
            let original = std::env::var("CSE_COMPARE_CRYSTAL").as_deref() == Ok("1");
            let tables = std::env::var("CSE_COMPARE_PC16").as_deref() == Ok("1");
            match (original, tables) {
                (true, true) => bail!("select a single comparison game"),
                (true, false) => "crystal",
                (false, true) => "pc16",
                (false, false) => profile,
            }
        } else {
            profile
        };
        let suite = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = suite.join(".local").join(profile);
        let pin = fs::read_to_string(suite.join("scripts").join(format!("{profile}.rev")))?;
        let built = fs::read_to_string(root.with_extension("rev"))
            .with_context(|| format!("run bash scripts/build-rom.sh {profile} first"))?;
        ensure!(
            built.trim() == pin.trim(),
            "stale {profile} build, expected {}",
            pin.trim()
        );
        let bytes = fs::read(root.join("pokecrystal.gbc"))
            .with_context(|| format!("run bash scripts/build-rom.sh {profile} first"))?;
        let symbols = parse_symbols(&fs::read_to_string(root.join("pokecrystal.sym"))?)?;
        let mut labels = BTreeMap::new();
        for (name, symbol) in &symbols {
            // BattleText marks the bank. Its first message shares the address.
            if symbol.address < 0x8000 && name != "BattleText" {
                let prev = labels
                    .entry((symbol.bank, symbol.address))
                    .or_insert_with(|| name.clone());
                if name < prev {
                    *prev = name.clone();
                }
            }
        }
        let crystal = if profile == "crystal" {
            let source = fs::read_to_string(root.join("constants/item_constants.asm"))?;
            Some(crate::crystal::Items::parse(&source)?)
        } else {
            None
        };
        let rom = Self {
            source: root,
            stat_exp: matches!(profile, "crystal" | "pc16"),
            crystal,
            bytes,
            symbols,
            labels,
        };
        ensure!(
            rom.bytes.get(0x134..0x13e) == Some(b"PM_CRYSTAL"),
            "unexpected game header"
        );
        let field = match profile {
            "core" | "crystal" | "pc16" => "wBattleMonDVs",
            "gen3" => "wBattleMonIVs",
            _ => bail!("unknown profile {profile}"),
        };
        rom.symbol(field)
            .with_context(|| format!("wrong symbols for {profile}"))?;
        // Check the banked Hidden Power prologue against its matching WRAM symbol.
        let hp = rom.symbol("HiddenPowerDamage")?;
        hp.breakpoint()?;
        let offset = usize::from(hp.bank) * 0x4000 + usize::from(hp.address & 0x3fff);
        let [lo, hi] = rom.symbol(field)?.address.to_le_bytes();
        ensure!(
            rom.bytes.get(offset..offset + 3) == Some(&[0x21, lo, hi]),
            "incompatible {profile} ROM and symbols"
        );
        Ok(rom)
    }

    /// The checkout that supplied this ROM and its symbols, including reference builds.
    pub fn source_dir(&self) -> &Path {
        &self.source
    }

    pub fn symbol(&self, name: &str) -> Result<Symbol> {
        self.symbols
            .get(name)
            .copied()
            .with_context(|| format!("missing symbol {name}"))
    }

    pub(crate) fn nearest(&self, bank: u16, addr: u16) -> &str {
        let bank = if addr < 0x4000 { 0 } else { bank };
        self.labels
            .range((bank, 0)..=(bank, addr))
            .next_back()
            .map_or("unknown", |(_, name)| name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_labels_and_skips_constants() -> Result<()> {
        let map = parse_symbols("; header\n001f VALUE\n02:4100 Routine.local ; comment\n")?;
        assert_eq!(map.len(), 1);
        assert_eq!(map["Routine.local"].breakpoint()?.bank, BankMatch::Rom(2));
        Ok(())
    }
    #[test]
    fn rejects_ambiguous_or_missing_labels() {
        for text in ["", "no:addr x", "00:0000 x\n00:0001 x", "02:4100"] {
            assert!(parse_symbols(text).is_err(), "{text}");
        }
    }
    #[test]
    fn rejects_invalid_banks() {
        assert!(
            Symbol {
                bank: 1,
                address: 0xc000
            }
            .ram()
            .is_err()
        );
        assert!(
            Symbol {
                bank: 0,
                address: 0x4000
            }
            .breakpoint()
            .is_err()
        );
    }
}
