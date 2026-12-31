//! Call a map command with the same little-endian operands as its script
//! macro. Put the bytes in an unused part of WRAM and check how far the
//! game's GetScriptByte advanced. No map interpreter or text box is needed.
use super::*;
use cse_test_suite::Rom;

mod locks;
mod names;

pub(super) fn command(b: &mut Emulator, name: &str, args: &[u8]) -> Result<u8> {
    let start = Rom::configured(PROFILE)?.symbol("wTilemap")?.address;
    b.write("wTilemap", args)?;
    b.set("wScriptBank", 1)?;
    b.write("wScriptPos", &start.to_le_bytes())?;
    b.call(name)?;
    assert_eq!(
        u16::from_le_bytes(b.read("wScriptPos")?),
        start + args.len() as u16,
        "{name}"
    );
    b.byte("wScriptVar")
}

pub(super) fn with_byte(b: &mut Emulator, command_name: &str, index: u16, n: u8) -> Result<u8> {
    let [lo, hi] = index.to_le_bytes();
    command(b, command_name, &[lo, hi, n])
}
