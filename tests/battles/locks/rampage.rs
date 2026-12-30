use super::*;
use item::{BITTER_BERRY, MIRACLEBERRY, NO_ITEM};

const LENGTH: &str = "BattleCommand_Rampage.ok";
fn begin(
    side: Side,
    movement: Move,
    length: u8,
    pp: u8,
    held: Item,
    setup: Move,
) -> Result<Battle> {
    let user = mon(MEW, [movement, SPLASH, SAFEGUARD])
        .level(40)
        .pp(movement, pp)
        .item(held);
    let mut b = battle(side, [user, reserve()], mon(SNORLAX, [SPLASH, PROTECT]))?;
    play(&mut b, side, setup, SPLASH)?;
    let first = play(b.roll_for(LENGTH, length - 2), side, movement, SPLASH)?;
    assert_eq!(first.hits.len(), 1);
    let active = first.after.active(side);
    assert_eq!(active.rampage_turns(), length - 1);
    assert!(!active.confused());
    assert_eq!(active.pp(movement), pp - 1);
    check_lock(&b, side)?;
    Ok(b)
}
fn duration(side: Side, movement: Move, length: u8, pp: u8) -> Result<()> {
    let mut b = begin(side, movement, length, pp, NO_ITEM, SPLASH)?;
    for turn in 2..=length {
        let t = play(&mut b, side, Continue, SPLASH)?;
        assert_eq!(t.hits[0].movement, movement);
        let user = t.after.active(side);
        assert_eq!(user.rampage_turns(), length - turn);
        assert_eq!(user.pp(movement), pp - 1);
        assert_eq!(user.confused(), turn == length);
        if turn < length {
            check_lock(&b, side)?;
        }
    }
    assert_eq!(b.party(side, 1)?.pp(movement), pp - 1);
    free(&b, side)
}

fn block(side: Side, movement: Move, length: u8) -> Result<()> {
    let mut b = begin(side, movement, length, 3, NO_ITEM, SPLASH)?;
    let t = play(&mut b, side, Continue, PROTECT)?;
    assert!(t.hits.is_empty());
    // Core continues through a blocked turn. On Gen3 an interruption
    // terminates the sequence without the exhaustion effect.
    let user = t.after.active(side);
    assert_eq!(user.rampaging(), crate::GEN == 2 && length == 3);
    assert_eq!(user.confused(), crate::GEN == 2 && length == 2);
    if user.rampaging() {
        check_lock(&b, side)
    } else {
        free(&b, side)
    }
}
fn first(side: Side, movement: Move, defender: Move, expected: bool) -> Result<()> {
    let user = mon(MEW, [movement, SPLASH]);
    let mut b = battle(side, [user, reserve()], mon(SNORLAX, [defender]))?;
    let t = play(&mut b, side, movement, defender)?;
    assert_eq!(t.hits.len(), usize::from(defender != PROTECT));
    assert_eq!(t.after.active(side).rampaging(), expected);
    Ok(())
}

fn fatigue(side: Side, movement: Move, setup: Move, held: Item, confused: bool) -> Result<()> {
    let mut b = begin(side, movement, 2, 3, held, setup)?;
    let t = play(&mut b, side, Continue, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.confused(), confused);
    assert_eq!(user.item, NO_ITEM);
    free(&b, side)
}

fn talk(side: Side, movement: Move) -> Result<()> {
    let user = mon(MEW, [movement, SLEEP_TALK, SPLASH]).status(Status::Sleep(3));
    let mut b = battle(side, [user, reserve()], mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.roll_for("BattleCommand_SleepTalk.sample_move", 0),
        side,
        SLEEP_TALK,
        SPLASH,
    )?;
    assert_eq!(t.hits[0].movement, movement);
    assert_eq!(
        t.after.active(side).pp(movement),
        t.before.active(side).pp(movement)
    );
    assert!(!t.after.active(side).confused());
    free(&b, side)
}

both_sides!(thrash_lasts_2_turns_with_1_pp, duration(THRASH, 2, 1));

both_sides!(thrash_lasts_2_turns_with_3_pp, duration(THRASH, 2, 3));

both_sides!(
    thrash_blocked_on_last_turn,
    block(THRASH, 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(thrash_lasts_3_turns_with_1_pp, duration(THRASH, 3, 1));

both_sides!(thrash_lasts_3_turns_with_3_pp, duration(THRASH, 3, 3));

both_sides!(
    thrash_blocked_on_middle_turn,
    block(THRASH, 3),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(
    thrash_blocked_on_entry,
    first(THRASH, PROTECT, crate::GEN == 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);
both_sides!(thrash_hits_on_entry, first(THRASH, SPLASH, true));

both_sides!(
    thrash_with_bitter_berry,
    fatigue(THRASH, SPLASH, BITTER_BERRY, false)
);

both_sides!(
    thrash_with_miracleberry,
    fatigue(THRASH, SPLASH, MIRACLEBERRY, false)
);

both_sides!(thrash_with_no_item, fatigue(THRASH, SPLASH, NO_ITEM, true));

both_sides!(
    thrash_after_safeguard,
    fatigue(THRASH, SAFEGUARD, NO_ITEM, crate::GEN == 3),
    ignore_gen3 = "Safeguard prevents Gen3 fatigue. See docs/regressions.md."
);
both_sides!(thrash_via_sleep_talk, talk(THRASH));

both_sides!(outrage_lasts_2_turns_with_1_pp, duration(OUTRAGE, 2, 1));

both_sides!(outrage_lasts_2_turns_with_3_pp, duration(OUTRAGE, 2, 3));

both_sides!(
    outrage_blocked_on_last_turn,
    block(OUTRAGE, 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(outrage_lasts_3_turns_with_1_pp, duration(OUTRAGE, 3, 1));

both_sides!(outrage_lasts_3_turns_with_3_pp, duration(OUTRAGE, 3, 3));

both_sides!(
    outrage_blocked_on_middle_turn,
    block(OUTRAGE, 3),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(
    outrage_blocked_on_entry,
    first(OUTRAGE, PROTECT, crate::GEN == 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);
both_sides!(outrage_hits_on_entry, first(OUTRAGE, SPLASH, true));

both_sides!(
    outrage_with_bitter_berry,
    fatigue(OUTRAGE, SPLASH, BITTER_BERRY, false)
);

both_sides!(
    outrage_with_miracleberry,
    fatigue(OUTRAGE, SPLASH, MIRACLEBERRY, false)
);

both_sides!(
    outrage_with_no_item,
    fatigue(OUTRAGE, SPLASH, NO_ITEM, true)
);

both_sides!(
    outrage_after_safeguard,
    fatigue(OUTRAGE, SAFEGUARD, NO_ITEM, crate::GEN == 3),
    ignore_gen3 = "Safeguard prevents Gen3 fatigue. See docs/regressions.md."
);
both_sides!(outrage_via_sleep_talk, talk(OUTRAGE));

both_sides!(
    petal_dance_lasts_2_turns_with_1_pp,
    duration(PETAL_DANCE, 2, 1)
);

both_sides!(
    petal_dance_lasts_2_turns_with_3_pp,
    duration(PETAL_DANCE, 2, 3)
);

both_sides!(
    petal_dance_blocked_on_last_turn,
    block(PETAL_DANCE, 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(
    petal_dance_lasts_3_turns_with_1_pp,
    duration(PETAL_DANCE, 3, 1)
);

both_sides!(
    petal_dance_lasts_3_turns_with_3_pp,
    duration(PETAL_DANCE, 3, 3)
);

both_sides!(
    petal_dance_blocked_on_middle_turn,
    block(PETAL_DANCE, 3),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);

both_sides!(
    petal_dance_blocked_on_entry,
    first(PETAL_DANCE, PROTECT, crate::GEN == 2),
    ignore_gen3 = "Protect does not cancel the Gen3 rampage. See docs/regressions.md."
);
both_sides!(petal_dance_hits_on_entry, first(PETAL_DANCE, SPLASH, true));

both_sides!(
    petal_dance_with_bitter_berry,
    fatigue(PETAL_DANCE, SPLASH, BITTER_BERRY, false)
);

both_sides!(
    petal_dance_with_miracleberry,
    fatigue(PETAL_DANCE, SPLASH, MIRACLEBERRY, false)
);

both_sides!(
    petal_dance_with_no_item,
    fatigue(PETAL_DANCE, SPLASH, NO_ITEM, true)
);

both_sides!(
    petal_dance_after_safeguard,
    fatigue(PETAL_DANCE, SAFEGUARD, NO_ITEM, crate::GEN == 3),
    ignore_gen3 = "Safeguard prevents Gen3 fatigue. See docs/regressions.md."
);
both_sides!(petal_dance_via_sleep_talk, talk(PETAL_DANCE));
