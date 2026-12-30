use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn restore(side: Side, start: u8, expected: u8, kept: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TACKLE, SPLASH])
            .item(item::MYSTERYBERRY)
            .pp(TACKLE, start),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.after.active(side).pp(TACKLE), expected);
    assert_eq!(b.party(side, 1)?.pp(TACKLE), expected);
    held(&b, side, kept)
}
both_sides!(restores_five_pp, restore(1, 5, item::NO_ITEM));
both_sides!(
    one_pp_left_is_enough_to_keep_the_berry,
    restore(2, 1, item::MYSTERYBERRY)
);
both_sides!(
    full_move_starts_with_a_normal_deduction,
    restore(35, 34, item::MYSTERYBERRY)
);

fn second(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, TACKLE])
            .pp(TACKLE, 1)
            .item(item::MYSTERYBERRY),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, TACKLE, SPLASH)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.after.active(side).pp(TACKLE), 4);
    assert_eq!(t.after.active(side).pp(SPLASH), 40);
    held(&b, side, item::NO_ITEM)
}
both_sides!(the_restored_move_can_be_selected_again, second());
