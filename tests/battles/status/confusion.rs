use super::*;

fn duration(side: Side, movement: Move, roll: u8, turns: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH, movement]))?;
    let t = play(b.roll_for(CONFUSE, roll), side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    t.messages.assert_has("BecameConfusedText");
    assert_eq!(t.after.active(side).confusion_turns, turns + 1);
    for left in (1..=turns).rev() {
        let t = play(b.rolls([128]), side, SPLASH, SPLASH)?;
        t.messages.assert_has("IsConfusedText");
        assert_eq!(t.after.active(side).confusion_turns, left);
    }
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    t.messages
        .assert_order(&["ConfusedNoMoreText", "UsedMoveText"]);
    assert!(!t.after.active(side).confused());
    assert_eq!(t.after.active(side).confusion_turns, 0);
    Ok(())
}

both_sides!(confuse_ray_lasts_1_turn, duration(CONFUSE_RAY, 0, 1));
both_sides!(confuse_ray_lasts_2_turns, duration(CONFUSE_RAY, 1, 2));
both_sides!(confuse_ray_lasts_3_turns, duration(CONFUSE_RAY, 2, 3));
both_sides!(confuse_ray_lasts_4_turns, duration(CONFUSE_RAY, 3, 4));

both_sides!(supersonic_lasts_1_turn, duration(SUPERSONIC, 0, 1));
both_sides!(supersonic_lasts_2_turns, duration(SUPERSONIC, 1, 2));
both_sides!(supersonic_lasts_3_turns, duration(SUPERSONIC, 2, 3));
both_sides!(supersonic_lasts_4_turns, duration(SUPERSONIC, 3, 4));

both_sides!(sweet_kiss_lasts_1_turn, duration(SWEET_KISS, 0, 1));
both_sides!(sweet_kiss_lasts_2_turns, duration(SWEET_KISS, 1, 2));
both_sides!(sweet_kiss_lasts_3_turns, duration(SWEET_KISS, 2, 3));
both_sides!(sweet_kiss_lasts_4_turns, duration(SWEET_KISS, 3, 4));

both_sides!(swagger_lasts_1_turn, duration(SWAGGER, 0, 1));
both_sides!(swagger_lasts_2_turns, duration(SWAGGER, 1, 2));
both_sides!(swagger_lasts_3_turns, duration(SWAGGER, 2, 3));
both_sides!(swagger_lasts_4_turns, duration(SWAGGER, 3, 4));

gen3_only! {
    both_sides!(teeter_dance_lasts_1_turn, duration(TEETER_DANCE, 0, 1));
    both_sides!(teeter_dance_lasts_2_turns, duration(TEETER_DANCE, 1, 2));
    both_sides!(teeter_dance_lasts_3_turns, duration(TEETER_DANCE, 2, 3));
    both_sides!(teeter_dance_lasts_4_turns, duration(TEETER_DANCE, 3, 4));
}

fn repeat(side: Side, first: Move, second: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH]),
        mon(SNORLAX, [SPLASH, CONFUSE_RAY, SWEET_KISS]),
    )?;
    play(b.roll_for(CONFUSE, 2), side, SPLASH, first)?;
    let t = play(
        b.rolls([128]).optional_roll_for(CONFUSE, 3),
        side,
        SPLASH,
        second,
    )?;
    assert_eq!(t.before.active(side).confusion_turns, 4);
    assert_eq!(t.after.active(side).confusion_turns, 3);
    t.messages.assert_absent("BecameConfusedText");
    Ok(())
}
both_sides!(
    a_second_ray_does_not_reset_the_timer,
    repeat(CONFUSE_RAY, CONFUSE_RAY)
);
both_sides!(
    sweet_kiss_cannot_renew_confuse_ray,
    repeat(CONFUSE_RAY, SWEET_KISS)
);
both_sides!(
    confuse_ray_cannot_renew_sweet_kiss,
    repeat(SWEET_KISS, CONFUSE_RAY)
);
both_sides!(timer_decreases_after_splash, repeat(CONFUSE_RAY, SPLASH));

fn act(side: Side, roll: u8, self_hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, SWORDS_DANCE]),
        mon(SNORLAX, [SPLASH, CONFUSE_RAY]),
    )?;
    play(b.roll_for(CONFUSE, 2), side, SPLASH, CONFUSE_RAY)?;
    let t = play(b.rolls([roll]), side, SWORDS_DANCE, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.hp < t.before.active(side).hp, self_hit);
    assert_eq!(t.messages.has("HurtItselfText"), self_hit);
    assert_eq!(
        after.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - u8::from(!self_hit)
    );
    assert_eq!(after.stage(Attack), if self_hit { 0 } else { 2 });
    Ok(())
}
both_sides!(self_hit_prevents_the_move, act(0, true));
both_sides!(last_self_hit_roll_costs_no_pp, act(127, true));
both_sides!(first_permitted_roll_spends_pp, act(128, false));
both_sides!(successful_move_costs_no_hp, act(255, false));
