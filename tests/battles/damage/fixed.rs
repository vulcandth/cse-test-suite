//! docs/sources.md#fixed-damage.
use crate::PROFILE;
use cse_test_suite::*;

fn fixed(index: u16, cases: &[(u8, u16, u16)]) -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(index)?;
        for &(level, hp, damage) in cases {
            b.set(&side.mon("Level"), level)?;
            b.put_word(&side.other().mon("HP"), hp)?;
            b.put_word("wCurDamage", 0xffff)?;
            b.call("BattleCommand_ConstantDamage")?;
            assert_eq!(
                b.word("wCurDamage")?,
                damage,
                "{PROFILE} {side:?} level {level}, target HP {hp}"
            );
        }
    }
    Ok(())
}

#[test]
fn sonic_boom() -> Result<()> {
    fixed(0x31, &[(5, 100, 20), (100, 100, 20)])
}
#[test]
fn dragon_rage() -> Result<()> {
    fixed(0x52, &[(5, 100, 40), (100, 100, 40)])
}
#[test]
fn seismic_toss() -> Result<()> {
    fixed(0x45, &[(5, 200, 5), (50, 200, 50), (100, 200, 100)])
}
#[test]
fn night_shade() -> Result<()> {
    fixed(0x65, &[(5, 200, 5), (50, 200, 50), (100, 200, 100)])
}
#[test]
fn super_fang() -> Result<()> {
    fixed(
        0xa2,
        &[
            (50, 1, 1),
            (50, 2, 1),
            (50, 3, 1),
            (50, 4, 2),
            (50, 255, 127),
            (50, 256, 128),
            (50, 513, 256),
        ],
    )
}
