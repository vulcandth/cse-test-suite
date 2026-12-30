//! docs/sources.md#screens. Compare pre-random damage with only the screen changed.
use crate::PROFILE;
use cse_test_suite::*;

fn check(movement: u16, matching: u8, other: u8) -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(movement)?;
        let mut damage = |screen| -> Result<u16> {
            b.set(&side.other().var("Screens"), screen)?;
            b.call("BattleCommand_DamageStats")?;
            b.call("BattleCommand_DamageCalc")?;
            b.word("wCurDamage")
        };
        let plain = damage(0)?;
        let protected = damage(matching)?;
        assert!(
            protected > 0 && protected < plain,
            "{side:?} unprotected={plain}, protected={protected}"
        );
        assert_eq!(damage(other)?, plain);
        assert_eq!(damage(other | matching)?, protected);
    }
    Ok(())
}

#[test]
fn reflect_against_tackle() -> Result<()> {
    check(0x21, 16, 8)
}
#[test]
fn light_screen_against_water_gun() -> Result<()> {
    check(0x37, 8, 16)
}
