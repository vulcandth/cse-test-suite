//! Exercise the battle-to-PC handoff at the ends of boxes and database banks.
use super::*;
fn full(size: usize, number: u8, count: u16) -> Result<Battle> {
    Battle::builder(vec![lead(); size], mon(EEVEE, [SPLASH]))
        .wild()
        .storage(number, count)
        .bag([(MASTER_BALL, 1), (POKE_BALL, 1)])
        .start()
}
fn destination(number: u8, count: u16, expected_box: u8, slot: u8) -> Result<()> {
    let mut b = full(6, number, count)?;
    assert!(b.boxed(expected_box, slot)?.is_none());
    let t = b.turn(use_item(MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(t.messages.has("CurBoxFullText"), expected_box != number);
    t.messages.assert_has("BallSentToPCText");
    assert_eq!(b.quantity(MASTER_BALL)?, 0);
    b.finish()?;
    assert_eq!(b.emulator().byte("wCurBox")? + 1, expected_box);
    assert_eq!(
        b.boxed(expected_box, slot)?.expect("new capture").species,
        EEVEE
    );
    assert_eq!(b.party(Player, 6)?.species, MEW);
    if count > 0 {
        let prev = count - 1;
        let boxed = b
            .boxed(1 + (prev / 20) as u8, 1 + (prev % 20) as u8)?
            .expect("previous occupant");
        assert_eq!(boxed.species, MEW);
        assert_eq!(boxed.moves, [SPLASH, TACKLE, NO_MOVE, NO_MOVE]);
    }
    Ok(())
}
#[test]
fn box_1_with_19_occupied() -> Result<()> {
    destination(1, 19, 1, 20)
}

#[test]
fn box_1_with_20_occupied() -> Result<()> {
    destination(1, 20, 2, 1)
}

#[test]
fn box_1_with_21_occupied() -> Result<()> {
    destination(1, 21, 2, 2)
}

#[test]
fn box_1_with_156_occupied() -> Result<()> {
    destination(1, 156, 8, 17)
}

#[test]
fn box_1_with_157_occupied() -> Result<()> {
    destination(1, 157, 8, 18)
}

#[test]
fn box_1_with_159_occupied() -> Result<()> {
    destination(1, 159, 8, 20)
}

#[test]
fn box_1_with_160_occupied() -> Result<()> {
    destination(1, 160, 9, 1)
}

#[test]
fn box_1_with_299_occupied() -> Result<()> {
    destination(1, 299, 15, 20)
}

#[test]
fn box_15_with_0_occupied() -> Result<()> {
    destination(15, 0, 15, 1)
}

#[test]
fn box_15_with_299_occupied() -> Result<()> {
    destination(15, 299, 15, 20)
}

#[test]
fn box_8_with_0_occupied() -> Result<()> {
    destination(8, 0, 8, 1)
}

#[test]
fn box_8_with_159_occupied() -> Result<()> {
    destination(8, 159, 8, 20)
}

fn refused(ball: Item) -> Result<()> {
    let mut b = full(6, 1, 300)?;
    let t = b.expect_refusal(use_item(ball)).turn(SPLASH, SPLASH)?;
    t.messages.assert_has("StorageFullText");
    assert_eq!(b.quantity(ball)?, 1);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.party_count()?, 6);
    assert!(!b.caught(EEVEE)?);
    assert_eq!(b.boxed(15, 20)?.expect("existing occupant").species, MEW);
    assert_eq!(b.player().pp(SPLASH), 39);
    Ok(())
}

#[test]
fn full_storage_blocks_a_master_ball() -> Result<()> {
    refused(MASTER_BALL)
}

#[test]
fn full_storage_blocks_a_poke_ball() -> Result<()> {
    refused(POKE_BALL)
}

#[test]
fn a_free_party_slot_bypasses_full_storage() -> Result<()> {
    let mut b = full(5, 1, 300)?;
    let t = b.turn(use_item(MASTER_BALL), SPLASH)?;
    t.messages.assert_absent("StorageFullText");
    assert_eq!(t.after.outcome, Outcome::Caught);
    b.finish()?;
    assert_eq!(b.quantity(MASTER_BALL)?, 0);
    assert_eq!(b.party(Player, 6)?.species, EEVEE);
    assert_eq!(b.boxed(15, 20)?.expect("existing occupant").species, MEW);
    Ok(())
}
