use super::*;

fn fast(side: Side, reply: Move, pp: u8) -> Result<Turn> {
    let mut b = battle(
        side,
        mon(EEVEE, [DRAGON_RAGE, TACKLE]).pp(DRAGON_RAGE, pp),
        mon(MEW, [SPLASH, ENCORE]),
    )?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    if reply == ENCORE && pp > 1 {
        b.roll_for(ENCORE_TIME, 0);
    }
    play(&mut b, side, TACKLE, reply)
}

fn attack(side: Side, reply: Move, expected: Move) -> Result<()> {
    let t = fast(side, reply, 4)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, expected);
    Ok(())
}
fn points(side: Side, reply: Move, checked: Move, cost: u8) -> Result<()> {
    let t = fast(side, reply, 4)?;
    assert_eq!(
        t.after.active(side).pp(checked),
        t.before.active(side).pp(checked) - cost
    );
    Ok(())
}
fn empty(side: Side, pp: u8, movement: Move, remaining: u8) -> Result<()> {
    let t = fast(side, ENCORE, pp)?;
    assert_eq!(t.hits[0].movement, movement);
    let user = t.after.active(side);
    assert_eq!(user.encore_turns, remaining);
    assert_eq!(user.encored_move, (remaining != 0).then_some(DRAGON_RAGE));
    Ok(())
}

both_sides!(is_forced_to_repeat_dragon_rage, attack(ENCORE, DRAGON_RAGE));
both_sides!(uses_tackle_without_encore, attack(SPLASH, TACKLE));
both_sides!(pays_for_the_forced_move, points(ENCORE, DRAGON_RAGE, 1));
both_sides!(
    keeps_the_pp_of_the_replaced_selection,
    points(ENCORE, TACKLE, 0)
);
both_sides!(pays_for_tackle_without_encore, points(SPLASH, TACKLE, 1));
both_sides!(
    keeps_dragon_rage_pp_without_encore,
    points(SPLASH, DRAGON_RAGE, 0)
);
both_sides!(already_empty_move_cannot_be_encored, empty(1, TACKLE, 0));
both_sides!(using_the_last_pp_ends_encore, empty(2, DRAGON_RAGE, 0));
both_sides!(one_pp_left_keeps_encore, empty(3, DRAGON_RAGE, 2));

fn duration(side: Side, turns: u8, reply: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH, TACKLE]), reserve()],
        mon(EEVEE, [SPLASH, ENCORE]),
    )?;
    play(b.roll_for(ENCORE_TIME, turns - 2), side, SPLASH, ENCORE)?;
    for left in (1..=turns).rev() {
        let user = b.state().active(side);
        assert_eq!(user.encored_move, Some(SPLASH));
        assert_eq!(user.encore_turns, left);
        assert!(!user.locked_in());
        b.check_action(side, switch(2))?;
        assert_eq!(b.fight_menu(side)?.actions, [Action::Move(SPLASH)]);
        let t = play(
            &mut b,
            side,
            Continue,
            if left == turns { reply } else { SPLASH },
        )?;
        assert_eq!(
            t.after.active(side).pp(SPLASH),
            t.before.active(side).pp(SPLASH) - 1
        );
    }
    assert_eq!(b.state().active(side).encored_move, None);
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits[0].movement, TACKLE);
    Ok(())
}

both_sides!(two_more_turns_after_a_slower_encore, duration(2, SPLASH));
both_sides!(three_more_turns_after_a_slower_encore, duration(3, SPLASH));
both_sides!(four_more_turns_after_a_slower_encore, duration(4, SPLASH));
both_sides!(five_more_turns_after_a_slower_encore, duration(5, SPLASH));
both_sides!(
    second_encore_does_not_refresh_the_timer,
    duration(2, ENCORE)
);
