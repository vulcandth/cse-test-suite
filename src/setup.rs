//! Translate PC-style fixtures into CSE's party format. Let the game allocate
//! IDs and calculate base stats, experience, status penalties and types.
use crate::{BattleBuilder, Emulator, Mon, SIDES, Side, Status, dex, nature};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::debug::Register;

pub(crate) fn roster<const GEN: u8>(options: &BattleBuilder<GEN>) -> Result<Emulator> {
    let profile = match GEN {
        2 => "core",
        3 => "gen3",
        _ => bail!("unsupported generation {GEN}"),
    };
    let mut emu = Emulator::new(profile, Side::Player)?;
    // Set mode skips the free switch offer after an opposing faint.
    emu.set(
        "wOptions",
        if options.style == crate::BattleStyle::Set {
            0xc0
        } else {
            0x80
        },
    )?;
    // New Bark Town. Level-up friendship uses a real map to compare
    // the current landmark against the party member's caught location.
    emu.set("wMapGroup", 24)?;
    emu.set("wMapNumber", 4)?;
    emu.set("wTimeOfDay", options.time as u8)?;
    ensure!(
        options.money <= 999_999 && options.mom.0 <= 999_999,
        "invalid money"
    );
    ensure!(
        matches!(options.mom.1, 0 | 1 | 2 | 4),
        "invalid savings rate"
    );
    emu.write("wMoney", &options.money.to_be_bytes()[1..])?;
    emu.write("wMomsMoney", &options.mom.0.to_be_bytes()[1..])?;
    // The two low switches together mean all four quarters.
    let quarters = if options.mom.1 == 4 { 3 } else { options.mom.1 };
    emu.set(
        "wMomSavingMoney",
        if options.mom == (0, 0) {
            0
        } else {
            0x80 | quarters
        },
    )?;
    if let Some(mount) = options.surfing {
        // PLAYER_SURF and PLAYER_SURF_PIKA use different sprites.
        emu.set(
            "wPlayerState",
            if mount == crate::species::PIKACHU {
                8
            } else {
                4
            },
        )?;
    }
    if options.elapsed_turns != 0 {
        ensure!(emu.gen3, "the battle clock is only present on Gen3");
        emu.set("wTotalBattleTurns", options.elapsed_turns)?;
    }
    if options.pokedex {
        emu.set("wStatusFlags", emu.byte("wStatusFlags")? | 1)?;
    }
    if let Some(&first) = options.unown.first() {
        let id = emu.allocate("Pokemon", crate::species::UNOWN.id())?;
        register(&mut emu, id, "SetSeenAndCaughtMon")?;
        emu.set("wFirstUnownSeen", first)?;
        let last = if emu.gen3 { 28 } else { 26 };
        for &form in &options.unown {
            ensure!((1..=last).contains(&form), "unknown Unown form");
            emu.set("wUnownLetter", form)?;
            emu.call("UpdateUnownDex")?;
        }
    }
    for &species in &options.registered {
        ensure!(
            emu.gen3 || species.id() <= dex::CORE_NUM_POKEMON,
            "missing species"
        );
        let id = emu.allocate("Pokemon", species.id())?;
        register(&mut emu, id, "SetSeenAndCaughtMon")?;
    }
    if options.goldenrod {
        emu.set("wStatusFlags2", emu.byte("wStatusFlags2")? | (1 << 6))?;
    }
    if options.tower {
        // Let the Tower caller select its battle rules, including Set mode.
        // Stop before it heals the party or loads a random opponent. The
        // fixture provides both rosters, including the desired HP and PP.
        let sp = emu.begin("RunBattleTowerTrainer")?;
        let start = emu
            .rom
            .symbol("StubbedTrainerRankings_Healings")?
            .breakpoint()?;
        ensure!(
            emu.until(&[start, crate::emulator::RETURN])? == start,
            "the Tower returned before setting up the trainer battle"
        );
        emu.reg(Register::SP, sp);
    }
    emu.set("wBattleType", options.kind as u8)?;
    if !options.wild {
        let class = options.trainer.unwrap_or(crate::trainer::FALKNER);
        emu.set("wOtherTrainerID", 1)?;
        emu.set("wOtherTrainerClass", class.id())?;
        emu.set("wTrainerClass", class.id())?;
        if options.trainer.is_some() {
            emu.call("GetTrainerAttributes")?;
        }
        if options.reward != 0 {
            emu.set("wEnemyTrainerBaseReward", options.reward)?;
        }
        if options.reward != 0 || options.trainer.is_some() {
            emu.set(
                "wCurPartyLevel",
                options.teams[1].0.last().context("empty team")?.level,
            )?;
            emu.call("ComputeTrainerReward")?;
        }
    }
    emu.set("wBattleMode", if options.wild { 1 } else { 2 })?;
    emu.set("wBattleParticipantsNotFainted", 1)?;
    emu.set("wBattleParticipantsIncludingFainted", 1)?;
    for side in SIDES {
        let team = &options.teams[side as usize].0;
        let party = side.names().2;
        let mut species = Vec::with_capacity(team.len() + 1);
        for (i, mon) in team.iter().enumerate() {
            let id = member(&mut emu, &format!("{party}Mon{}", i + 1), mon)
                .with_context(|| format!("setting up {side:?} slot {}", i + 1))?;
            for suffix in ["Nickname", "OT"] {
                emu.write(&format!("{party}Mon{}{suffix}", i + 1), &[0x80, 0x50])?;
            }
            species.push(if mon.egg { 0xfd } else { id });
        }
        emu.set(&format!("{party}Count"), team.len() as u8)?;
        species.push(0xff);
        emu.write(&format!("{party}Species"), &species)?;
    }
    if options.kind == crate::WildKind::Contest {
        emu.call("ContestDropOffMons")?;
        ensure!(
            emu.byte("wScriptVar")? == 0 && emu.byte("wPartyCount")? == 1,
            "contest officer refused the team"
        );
        emu.set("wParkBallsRemaining", options.contest.balls)?;
        if let Some(entry) = &options.contest.previous {
            let id = member(&mut emu, "wContestMon", entry)?;
            register(&mut emu, id, "SetSeenAndCaughtMon")?;
        }
    }
    if options.storage.is_some() || options.wild {
        emu.write("wPlayerName", &[0x80, 0x50])?;
        let (number, count) = options.storage.unwrap_or((1, 0));
        crate::storage::initialize(&mut emu, number, count)?;
    }
    crate::bag::prepare(&mut emu, &options.bag)?;
    emu.set("wCurPartyMon", 0)?;
    Ok(emu)
}

pub(crate) fn init_leads(emu: &mut Emulator) -> Result<()> {
    emu.call("InitBattleMon")?;
    // The lead skips SendOutPlayerMon, which normally makes this check.
    emu.call("CheckAmuletCoin")?;
    emu.call("ResetEnemyStatLevels")?;
    emu.call("ResetPlayerStatLevels")?;
    emu.call("NewEnemyMonStatus")?;
    emu.call("NewBattleMonStatus")?;
    Ok(())
}

pub(crate) fn start<const GEN: u8>(options: &BattleBuilder<GEN>) -> Result<Emulator> {
    let mut emu = roster(options)?;
    opponent(&mut emu, 1)?;
    if !options.tower {
        // The fixture supplies the lead directly, bypassing LoadEnemyMon.
        // Run the same dex flag operation as an ordinary encounter.
        let species = emu.byte("wTempEnemyMonSpecies")?;
        register(&mut emu, species, "SetSeenMon")?;
    }
    if options.wild {
        // InitEnemyWildmon records the first glyph even if the player
        // does not catch it. Let the ROM extract it from the enemy record.
        if options.teams[1].0[0].species == crate::species::UNOWN {
            let label = if emu.gen3 {
                "wEnemyMonForm"
            } else {
                "wEnemyMonDVs"
            };
            let addr = emu.rom.symbol(label)?.address;
            emu.call_with("GetUnownLetter", &[(Register::HL, addr)])?;
            if emu.byte("wFirstUnownSeen")? == 0 {
                emu.set("wFirstUnownSeen", emu.byte("wUnownLetter")?)?;
            }
        }
        emu.write("wWildMonMoves", &emu.read::<4>("wEnemyMonMoves")?)?;
        emu.write("wWildMonPP", &emu.read::<4>("wEnemyMonPP")?)?;
    }
    init_leads(&mut emu)?;
    for side in SIDES {
        let lead = &options.teams[side as usize].0[0];
        let active = crate::Member::read(&emu, side.names().0)?;
        let original = crate::state::party(&emu, side, 1)?;
        ensure!(
            active.species == lead.species
                && active.item == lead.item
                && active.hp == original.hp
                && active.max_hp == original.max_hp
                && active.level == lead.level
                && active.status == original.status
                && active.moves == original.moves
                && active.remaining_pp == original.remaining_pp
                && active.pp_up_counts == original.pp_up_counts,
            "inconsistent {side:?} lead: {active:?} from {original:?}"
        );
        if lead.status == Status::Toxic {
            emu.set(&side.var("SubStatus5"), 1)?;
        }
        let mut levels = [7; 7];
        let mut configured = [false; 7];
        for &(target, stat, value) in &options.stages {
            if target == side {
                ensure!((-6..=6).contains(&value), "stage outside -6..=6");
                ensure!(
                    !configured[stat as usize],
                    "duplicate {side:?} {stat:?} stage"
                );
                configured[stat as usize] = true;
                levels[stat as usize] = (value + 7) as u8;
            }
        }
        if levels != [7; 7] {
            emu.write(&side.var("StatLevels"), &levels)?;
            emu.set("wApplyStatLevelMultipliersToEnemy", side as u8)?;
            emu.call("ApplyStatLevelMultiplierOnAllStats")?;
            emu.call(if side == Side::Player {
                "ApplyStatusEffectOnPlayerStats"
            } else {
                "ApplyStatusEffectOnEnemyStats"
            })?;
        }
    }
    emu.set("hBattleTurn", 0)?;
    Ok(emu)
}

// Ordinary trainer entry generates new IVs/DVs from the trainer class. A
// scripted opponent instead starts with the requested party record. Keep
// link and Tower entry separate so their copying logic can be tested intact.
pub(crate) fn opponent(emu: &mut Emulator, slot: u8) -> Result<()> {
    let prefix = format!("wOTPartyMon{slot}");
    let src = |name: &str| format!("{prefix}{name}");
    emu.set("wCurOTMon", slot - 1)?;
    emu.write("wEnemyMonSpecies", &emu.read::<6>(&src("Species"))?)?;
    if emu.gen3 {
        emu.write("wEnemyMonIVs", &emu.read::<11>(&src("IVs"))?)?;
    } else {
        emu.write("wEnemyMonDVs", &emu.read::<7>(&src("DVs"))?)?;
    }
    emu.write("wEnemyMonLevel", &emu.read::<17>(&src("Level"))?)?;
    emu.write("wEnemyMonNickname", &emu.read::<11>(&src("Nickname"))?)?;
    emu.write("wEnemyStats", &emu.read::<10>(&src("Attack"))?)?;
    let id = emu.byte(&src("Species"))?;
    emu.set("wTempEnemyMonSpecies", id)?;
    emu.set("wCurSpecies", id)?;
    emu.call("GetBaseData")?;
    emu.write("wEnemyMonType1", &emu.read::<2>("wBaseType1")?)?;
    emu.write("wEnemyMonBaseStats", &emu.read::<5>("wBaseStats")?)?;
    emu.set("wEnemyMonCatchRate", emu.byte("wBaseCatchRate")?)?;
    emu.set("wEnemyMonBaseExp", emu.byte("wBaseExp")?)?;
    emu.call("ApplyStatusEffectOnEnemyStats")?;
    Ok(())
}

fn member(emu: &mut Emulator, prefix: &str, mon: &Mon) -> Result<u8> {
    let field = |s: &str| format!("{prefix}{s}");
    if !emu.gen3 {
        ensure!(
            mon.species.id() <= dex::CORE_NUM_POKEMON,
            "{:?} is missing from Core",
            mon.species
        );
        ensure!(
            mon.nature == nature::HARDY && mon.ivs == [31; 6] && mon.form == 1 && !mon.female,
            "Core uses DVs for stats and gender"
        );
    } else {
        ensure!(mon.dvs == [15; 6], "use ivs for Gen3");
    }
    let id = emu.allocate("Pokemon", mon.species.id())?;
    let item = emu.allocate(
        "Item",
        mon.item
            .index(emu.gen3)
            .with_context(|| format!("{:?} is absent", mon.item))?,
    )?;
    emu.set(&field("Species"), id)?;
    emu.set(&field("Item"), item)?;
    emu.set(&field("Level"), mon.level)?;
    emu.set(&field("Status"), mon.status.encode()?)?;
    emu.set(&field("Happiness"), mon.happiness)?;
    emu.set(&field("PokerusStatus"), mon.pokerus)?;
    emu.put_word(&field("ID"), mon.ot_id)?;
    ensure!(
        emu.gen3 || mon.caught_location < 128,
        "Core uses a seven-bit landmark"
    );
    emu.set(&field("CaughtLocation"), mon.caught_location)?;
    if mon.caught_level != 0 {
        ensure!(
            mon.caught_level <= mon.level && (emu.gen3 || mon.caught_level < 64),
            "invalid met level"
        );
        emu.set(&field("CaughtLevel"), mon.caught_level)?;
    }
    if mon.caught_ball != crate::item::NO_ITEM {
        ensure!(emu.gen3, "Core does not store a caught ball");
        let index = mon
            .caught_ball
            .index(true)
            .context("ball is absent from Gen3")?;
        ensure!((0x200..0x23f).contains(&index), "expected a ball");
        emu.set(&field("CaughtBall"), (index as u8) + 1)?;
    }
    let effort = if emu.rom.stat_exp {
        ensure!(
            mon.evs == [0; 6],
            "only zero EVs are comparable to zero stat experience"
        );
        "HPExp"
    } else {
        emu.write(&field("EVs"), &mon.evs)?;
        "EVs"
    };
    if emu.gen3 {
        let [hp, atk, def, spe, spa, spd] = mon.ivs;
        emu.write(
            &field("IVs"),
            &[
                atk | ((spe >> 3) << 5),
                def | (spe << 5),
                spa | ((hp >> 3) << 5),
                spd | (hp << 5),
            ],
        )?;
        emu.write(
            &field("Personality"),
            &[
                mon.nature.id(),
                mon.form | ((mon.female as u8) << 7) | ((mon.egg as u8) << 6),
            ],
        )?;
    } else {
        let [hp, atk, def, spe, spa, spd] = mon.dvs;
        ensure!(spa == spd, "Core uses one Special DV");
        ensure!(
            hp == ((atk & 1) << 3) | ((def & 1) << 2) | ((spe & 1) << 1) | (spa & 1),
            "Core HP DV must match parity of other DVs"
        );
        emu.write(&field("DVs"), &[(atk << 4) | def, (spe << 4) | spa])?;
    }
    let mut moves = [0; 4];
    let mut pp = [0; 4];
    for (i, &m) in mon.moves.iter().enumerate() {
        ensure!(
            emu.gen3 || m.id() <= dex::CORE_NUM_ATTACKS,
            "{m:?} is missing from Core"
        );
        emu.load_move(m.id())?;
        moves[i] = emu.allocate("Move", m.id())?;
        pp[i] = mon.initial_pp(m, emu.byte("wPlayerMoveStructPP")?)?;
    }
    emu.write(&field("Moves"), &moves)?;
    emu.write(&field("PP"), &pp)?;
    emu.set("wCurSpecies", id)?;
    emu.set("wCurPartySpecies", id)?;
    emu.set("wCurPartyLevel", mon.level)?;
    emu.call("GetBaseData")?;
    let current = experience(emu, mon.level)?;
    let exp = if let Some(distance) = mon.xp_to_next {
        experience(emu, mon.level + 1)?
            .checked_sub(distance)
            .filter(|&e| e >= current)
            .context("xp_to_next exceeds level")?
    } else {
        current
    };
    emu.write(&field("Exp"), &exp.to_be_bytes()[1..])?;
    emu.reg(Register::HL, emu.rom.symbol(&field(effort))?.address - 1);
    emu.reg(Register::DE, emu.rom.symbol(&field("MaxHP"))?.address);
    emu.reg(Register::BC, 0x0100);
    emu.call("CalcMonStats")?;
    let maximum = emu.word(&field("MaxHP"))?;
    let hp = mon.hp.unwrap_or(maximum);
    ensure!(
        hp <= maximum && maximum > 0,
        "invalid starting HP {hp}/{maximum}"
    );
    emu.put_word(&field("HP"), hp)?;
    Ok(id)
}

fn experience(emu: &mut Emulator, level: u8) -> Result<u32> {
    emu.reg(Register::DE, u16::from(level) << 8);
    emu.call("CalcExpAtLevel")?;
    Ok(u32::from_be_bytes(emu.read("hProduct")?))
}

fn register(emu: &mut Emulator, id: u8, routine: &str) -> Result<()> {
    // Crystal passes a zero-based flag number. CSE resolves the one-byte
    // battle ID to a species index before looking up the flag.
    let input = if emu.rom.crystal.is_some() {
        id - 1
    } else {
        id
    };
    emu.call_with(routine, &[(Register::AF, u16::from(input) << 8)])?;
    Ok(())
}
