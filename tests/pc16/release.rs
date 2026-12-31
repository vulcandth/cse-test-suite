//! Inspect Bill's PC's release decision, without confirming a release.
use super::{storage::*, withdrawal::party, *};
use cse_test_suite::Move as Attack;

const BOX: u16 = 0x0101;

fn decision(b: &mut Emulator, location: u16) -> Result<u8> {
    Ok(b.call_with("BillsPC_CanReleaseMon", &[(BC, location)])?.a)
}

fn release(movement: Attack, hm: bool, location: u16, slot: usize) -> Result<()> {
    let mut b = empty_boxes()?;
    let mut record = Record {
        species: species::MEW,
        moves: [moves::TACKLE, moves::GROWL, moves::REST, moves::DIG],
        ..Record::default()
    };
    record.moves[slot] = movement;
    if location == BOX {
        stored(&mut b, record, 2, LAST, BOX)?;
    } else {
        party(&mut b, record)?;
    }
    let can_release = decision(&mut b, location)?;
    record.check_indexes(&mut b)?;
    assert_eq!(can_release, if hm { 3 } else { 0 });
    Ok(())
}

macro_rules! movement {
    ($name:ident, $attack:ident, $hm:expr $(, $attr:meta)?) => {
        mod $name {
            use super::*;

            #[test]
            $(#[$attr])?
            fn party() -> Result<()> {
                release(moves::$attack, $hm, 2, 0)
            }

            #[test]
            $(#[$attr])?
            fn boxed() -> Result<()> {
                release(moves::$attack, $hm, BOX, 3)
            }
        }
    };
}

movement!(cut, CUT, true);
movement!(fly, FLY, true);
movement!(surf, SURF, true);
movement!(strength, STRENGTH, true);
movement!(flash, FLASH, true);
movement!(waterfall, WATERFALL, true);
movement!(headbutt, HEADBUTT, false);
movement!(teleport, TELEPORT, false);
core_only! {
    movement!(rock_smash, ROCK_SMASH, false);
    movement!(whirlpool, WHIRLPOOL, true);
}
gen3_only! {
    movement!(rock_smash, ROCK_SMASH, true, ignore = "Gen3 uses the Core HM list. See docs/regressions.md.");
    movement!(whirlpool, WHIRLPOOL, false, ignore = "Gen3 uses the Core HM list. See docs/regressions.md.");
    movement!(dive, DIVE, true, ignore = "Gen3 uses the Core HM list. See docs/regressions.md.");
}

#[test]
fn empty_box_slot() -> Result<()> {
    let mut b = empty_boxes()?;
    assert_eq!(decision(&mut b, BOX)?, 4);
    Ok(())
}

#[test]
fn last_healthy_member_before_the_move_check() -> Result<()> {
    let mut b = empty_boxes()?;
    party(&mut b, Record::default())?;
    b.put_word("wPartyMon1HP", 0)?;
    assert_eq!(decision(&mut b, 2)?, 1);
    Ok(())
}

#[test]
fn boxed_egg_before_the_move_check() -> Result<()> {
    let mut b = empty_boxes()?;
    stored(
        &mut b,
        Record {
            egg: true,
            ..Record::default()
        },
        2,
        LAST,
        BOX,
    )?;
    assert_eq!(decision(&mut b, BOX)?, 2);
    Ok(())
}
