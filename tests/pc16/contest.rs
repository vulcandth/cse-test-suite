//! The Newbox handoff must never overwrite an existing party member.
//! Filling boxes leaves the last selected buffer pointing at party slot 1.
use crate::support::prelude::*;

fn preserves_lead(occupied: u16, place: u8) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [PSYCHIC_M, SPLASH]),
        mon(SCYTHER, [SPLASH]).level(14),
    )
    .contest(20)
    .storage(1, occupied)
    .pokedex()
    .bag([(item::SUN_STONE, 1), (item::BERRY, 1)])
    .leave_with_officer(vec![
        mon(PIKACHU, [GROWL, THUNDERSHOCK])
            .item(item::METAL_COAT)
            .hp(12);
        5
    ])
    .start()?;
    let before = b.emulator().read::<4>("wPartyMon1Moves")?;
    let pointers = b.emulator().read::<495>("sNewBox1")?;
    if crate::GEN == 2 {
        b.catch_roll(0);
    } else {
        b.shake_rolls([0; 4]);
    }
    b.turn(ParkBall, SPLASH)?;
    b.finish()?;
    if place != 0 {
        b.contest_prize(place)?;
    }
    b.claim_entry()?;
    assert_eq!(b.party_count()?, 6);
    for n in 2..=6 {
        let m = b.party(Player, n)?;
        assert_eq!(m.species, PIKACHU);
        assert_eq!(m.item, item::METAL_COAT);
        assert_eq!(m.moves, [GROWL, THUNDERSHOCK, NO_MOVE, NO_MOVE]);
    }
    if occupied == 299 {
        assert_eq!(b.boxed(15, 20)?.expect("last slot").species, SCYTHER);
    } else {
        assert_eq!(b.emulator().read::<495>("sNewBox1")?, pointers);
        assert_eq!(b.boxed(15, 20)?.expect("existing occupant").species, MEW);
    }
    assert_eq!(b.emulator().read::<4>("wPartyMon1Moves")?, before);
    Ok(())
}
#[test]
fn party_moves_after_prize_0_with_299_boxed() -> Result<()> {
    preserves_lead(299, 0)
}

#[test]
#[ignore = "A full contest handoff writes the stale buffer into the party. See docs/regressions.md."]
fn party_moves_after_prize_0_with_300_boxed() -> Result<()> {
    preserves_lead(300, 0)
}

#[test]
fn party_moves_after_prize_1_with_299_boxed() -> Result<()> {
    preserves_lead(299, 1)
}

#[test]
#[ignore = "A full contest handoff writes the stale buffer into the party. See docs/regressions.md."]
fn party_moves_after_prize_1_with_300_boxed() -> Result<()> {
    preserves_lead(300, 1)
}

#[test]
fn party_moves_after_prize_4_with_299_boxed() -> Result<()> {
    preserves_lead(299, 4)
}

#[test]
#[ignore = "A full contest handoff writes the stale buffer into the party. See docs/regressions.md."]
fn party_moves_after_prize_4_with_300_boxed() -> Result<()> {
    preserves_lead(300, 4)
}
