//! From the Tower sampler to the first turn, including the conversion
//! from wide IDs to the compressed battle party. Compare with the party
//! immediately before sending it out, without decoding a corrupt status.
use crate::support::prelude::*;
use cse_test_suite::Emulator;

fn room(level: u8) -> Result<Emulator> {
    let mut b = Battle::builder(
        [
            mon(SNORLAX, [SPLASH]).level(level),
            mon(MEW, [SPLASH]).level(level),
            mon(PIKACHU, [SPLASH]).level(level),
        ],
        mon(EEVEE, [TACKLE]),
    )
    .tower()
    .roster()?;
    b.set("wBTChoiceOfLvlGroup", level / 10)?;
    b.call("ResetBattleTowerTrainersSRAM")?;
    let second = if level == 30 { 2 } else { 1 };
    assert_eq!(b.tower_draws(&[0, 0, second, second + 1])?, 4);
    b.call("ReadBTTrainerParty")?;
    assert_eq!(b.byte("wOTPartyCount")?, 3);
    for slot in 1..=3 {
        assert_eq!(b.byte(&format!("wOTPartyMon{slot}Level"))?, level);
    }
    Ok(b)
}

fn ready(b: &Emulator, name: &str) -> Result<(u8, u8, u16, u16)> {
    let field = |f: &str| format!("{name}{f}");
    Ok((
        b.byte(&field("Level"))?,
        b.byte(&field("Status"))?,
        b.word(&field("HP"))?,
        b.word(&field("MaxHP"))?,
    ))
}
fn stats(b: &Emulator, name: &str) -> Result<[u16; 5]> {
    let mut stats = [0; 5];
    for (i, f) in ["Attack", "Defense", "Speed", "SpclAtk", "SpclDef"]
        .iter()
        .enumerate()
    {
        stats[i] = b.word(&format!("{name}{f}"))?;
    }
    Ok(stats)
}
fn check(level: u8, entry: Entry, field: Field) -> Result<()> {
    let mut b = room(level)?;
    let slot = match entry {
        Entry::Lead => 1,
        Entry::Switch(n) | Entry::Forced(n) | Entry::Replacement(n) => n,
    };
    let party = format!("wOTPartyMon{slot}");
    let health = ready(&b, &party)?;
    assert_eq!(health.0, level);
    assert_eq!(health.1, 0);
    assert_ne!(health.2, 0);
    assert_eq!(health.2, health.3);
    let original = stats(&b, &party)?;
    let ids = b.read::<6>(&format!("{party}Species"))?;
    let pp = b.read::<4>(&format!("{party}PP"))?;
    b.send_out(Entry::Lead)?;
    if entry != Entry::Lead {
        b.send_out(entry)?;
    }
    assert_eq!(b.read::<6>("wEnemyMonSpecies")?, ids);
    assert_eq!(b.read::<4>("wEnemyMonPP")?, pp);
    assert_eq!(ready(&b, &party)?, health);
    match field {
        Field::Identity => {}
        Field::Health => assert_eq!(ready(&b, "wEnemyMon")?, health),
        Field::Stats => assert_eq!(stats(&b, "wEnemyMon")?, original),
    }
    Ok(())
}
#[derive(Clone, Copy)]
enum Field {
    Identity,
    Health,
    Stats,
}
#[test]
fn room_10_identity() -> Result<()> {
    check(10, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_10_health() -> Result<()> {
        check(10, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_10_stats() -> Result<()> {
        check(10, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_20_identity() -> Result<()> {
    check(20, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_20_health() -> Result<()> {
        check(20, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_20_stats() -> Result<()> {
        check(20, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_30_identity() -> Result<()> {
    check(30, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_30_health() -> Result<()> {
        check(30, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_30_stats() -> Result<()> {
        check(30, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_40_identity() -> Result<()> {
    check(40, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_40_health() -> Result<()> {
        check(40, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_40_stats() -> Result<()> {
        check(40, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_50_identity() -> Result<()> {
    check(50, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_health() -> Result<()> {
        check(50, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_stats() -> Result<()> {
        check(50, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_60_identity() -> Result<()> {
    check(60, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_60_health() -> Result<()> {
        check(60, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_60_stats() -> Result<()> {
        check(60, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_70_identity() -> Result<()> {
    check(70, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_70_health() -> Result<()> {
        check(70, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_70_stats() -> Result<()> {
        check(70, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_80_identity() -> Result<()> {
    check(80, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_80_health() -> Result<()> {
        check(80, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_80_stats() -> Result<()> {
        check(80, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_90_identity() -> Result<()> {
    check(90, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_90_health() -> Result<()> {
        check(90, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_90_stats() -> Result<()> {
        check(90, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_100_identity() -> Result<()> {
    check(100, Entry::Lead, Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_100_health() -> Result<()> {
        check(100, Entry::Lead, Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_100_stats() -> Result<()> {
        check(100, Entry::Lead, Field::Stats)
    }
}

#[test]
fn room_50_slot_2_identity() -> Result<()> {
    check(50, Entry::Switch(2), Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_slot_2_health() -> Result<()> {
        check(50, Entry::Switch(2), Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_slot_2_stats() -> Result<()> {
        check(50, Entry::Switch(2), Field::Stats)
    }
}

#[test]
fn room_50_slot_3_identity() -> Result<()> {
    check(50, Entry::Replacement(3), Field::Identity)
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_slot_3_health() -> Result<()> {
        check(50, Entry::Replacement(3), Field::Health)
    }
}

gen3_regression! {
    "Gen3 starts the opponent record one byte too early. See docs/regressions.md.",
    #[test]
    fn room_50_slot_3_stats() -> Result<()> {
        check(50, Entry::Replacement(3), Field::Stats)
    }
}
