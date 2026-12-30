use super::*;
use item::{MYSTERYBERRY, NO_ITEM};

const MOVES: [Move; 4] = [SPLASH, AGILITY, AMNESIA, DEFENSE_CURL];

fn slot(side: Side, index: usize, start: u8, expected: u8, kept: Item) -> Result<()> {
    let movement = MOVES[index];
    let holder = mon(MEW, MOVES)
        .item(MYSTERYBERRY)
        .pp_ups(movement, 2)
        .pp(movement, start);
    let mut b = battle(side, holder, mon(EKANS, [SPLASH]))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let active = t.after.active(side);
    let party = b.party(side, 1)?;
    for m in MOVES {
        let pp = if m == movement {
            expected
        } else {
            t.before.active(side).pp(m)
        };
        assert_eq!(active.pp(m), pp);
        assert_eq!(party.pp(m), pp);
    }
    assert_eq!(active.pp_ups(movement), 2);
    assert_eq!(party.pp_ups(movement), 2);
    held(&b, side, kept)
}

both_sides!(first_slot_at_zero, slot(0, 1, 5, NO_ITEM));
both_sides!(first_slot_with_one_left, slot(0, 2, 1, MYSTERYBERRY));

both_sides!(second_slot_at_zero, slot(1, 1, 5, NO_ITEM));
both_sides!(second_slot_with_one_left, slot(1, 2, 1, MYSTERYBERRY));

both_sides!(third_slot_at_zero, slot(2, 1, 5, NO_ITEM));
both_sides!(third_slot_with_one_left, slot(2, 2, 1, MYSTERYBERRY));

both_sides!(fourth_slot_at_zero, slot(3, 1, 5, NO_ITEM));
both_sides!(fourth_slot_with_one_left, slot(3, 2, 1, MYSTERYBERRY));

fn depleted(side: Side, earlier: u8, first: u8, second: u8) -> Result<()> {
    let holder = mon(MEW, MOVES)
        .item(MYSTERYBERRY)
        .pp(AGILITY, earlier)
        .pp(AMNESIA, 1);
    let mut b = battle(side, holder, mon(EKANS, [SPLASH]))?;
    let t = play(&mut b, side, AMNESIA, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.pp(AGILITY), first);
    assert_eq!(active.pp(AMNESIA), second);
    held(&b, side, NO_ITEM)
}
both_sides!(first_empty_slot_takes_precedence, depleted(0, 5, 0));
both_sides!(an_earlier_nonempty_slot_is_skipped, depleted(1, 1, 5));

fn sketch(side: Side) -> Result<()> {
    let holder = mon(SMEARGLE, [SPLASH, SKETCH])
        .pp(SKETCH, 0)
        .item(MYSTERYBERRY);
    let mut b = battle(side, holder, mon(EKANS, [SPLASH]))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).pp(SKETCH), 1);
    assert_eq!(b.party(side, 1)?.pp(SKETCH), 1);
    held(&b, side, NO_ITEM)
}
both_sides!(sketch_stops_at_one_pp, sketch());
