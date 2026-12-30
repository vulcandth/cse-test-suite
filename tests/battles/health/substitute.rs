//! docs/sources.md#substitute. Stop before the success/failure UI.
use crate::PROFILE;
use cse_test_suite::*;

fn transaction(hp: u16, existing: bool, remaining: u16, created: bool) -> Result<()> {
    const FLAG: u8 = 1 << 4;
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(0xa4)?;
        b.put_word(&side.mon("MaxHP"), 403)?;
        b.put_word(&side.mon("HP"), hp)?;
        b.set(&side.var("SubStatus4"), if existing { FLAG } else { 0 })?;
        b.set(&side.var("SubstituteHP"), if existing { 37 } else { 0 })?;
        assert_eq!(
            b.substitute()?,
            created,
            "{PROFILE} {side:?} {hp}/403, existing={existing}"
        );
        assert_eq!(b.word(&side.mon("HP"))?, remaining, "{side:?} {hp}/403");
        assert_eq!(
            b.byte(&side.var("SubStatus4"))? & FLAG != 0,
            existing || created
        );
        if existing || created {
            assert_eq!(
                b.byte(&side.var("SubstituteHP"))?,
                if existing { 37 } else { 100 }
            );
        }
    }
    Ok(())
}

#[test]
fn needs_more_hp_than_cost() -> Result<()> {
    transaction(99, false, 99, false)?;
    transaction(100, false, 100, false)?;
    transaction(101, false, 1, true)
}
#[test]
fn borrow_across_hp_bytes() -> Result<()> {
    transaction(355, false, 255, true)?;
    transaction(356, false, 256, true)
}
#[test]
fn existing_substitute_prevents_second_payment() -> Result<()> {
    transaction(403, false, 303, true)?;
    transaction(403, true, 403, false)
}
