use super::*;

fn same_turn(side: Side, selected: Move, reply: Move, hits: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [DRAGON_RAGE, WATER_GUN]),
        mon(MEW, [SPLASH, DISABLE]),
    )?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    if reply == DISABLE {
        b.roll_for(DISABLE_TIME, 3);
    }
    let t = play(&mut b, side, selected, reply)?;
    assert_eq!(t.hits.len(), usize::from(hits));
    if hits != 0 {
        assert_eq!(t.hits[0].movement, selected);
    }
    let user = t.after.active(side);
    assert_eq!(user.pp(selected), t.before.active(side).pp(selected) - hits);
    assert_eq!(
        user.disabled_move,
        (reply == DISABLE).then_some(DRAGON_RAGE)
    );
    // With the same roll as a slower Disable, Gen III has four turns left.
    let remaining = if crate::GEN == 3 { 4 } else { 3 };
    assert_eq!(
        user.disable_turns,
        if reply == DISABLE { remaining } else { 0 }
    );
    Ok(())
}

both_sides!(
    faster_disable_prevents_the_hit_and_pp_use,
    same_turn(DRAGON_RAGE, DISABLE, 0),
    ignore_gen3 = "The remaining Disable count depends on move order. See docs/regressions.md."
);
both_sides!(
    a_different_move_can_hit_on_the_turn_of_disable,
    same_turn(WATER_GUN, DISABLE, 1),
    ignore_gen3 = "The remaining Disable count depends on move order. See docs/regressions.md."
);
both_sides!(
    a_repeat_without_disable_spends_pp,
    same_turn(DRAGON_RAGE, SPLASH, 1)
);

// CSE's PP Up fix must consider only the low six bits in the other slot.
fn no_choice(side: Side, ups: u8, other_pp: u8, chosen: Move) -> Result<()> {
    let user = mon(EEVEE, [DRAGON_RAGE, WATER_GUN])
        .pp_ups(DRAGON_RAGE, ups)
        .pp_ups(WATER_GUN, ups)
        .pp(WATER_GUN, other_pp);
    let mut b = battle(side, user, mon(MEW, [SPLASH, DISABLE]))?;
    play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    let blocked = play(b.roll_for(DISABLE_TIME, 3), side, DRAGON_RAGE, DISABLE)?;
    assert!(blocked.hits.is_empty());
    assert_eq!(blocked.after.active(side).disabled_move, Some(DRAGON_RAGE));
    let menu = b.fight_menu(side)?;
    assert_eq!(menu.actions, [Action::Move(chosen)]);
    assert!(
        menu.blocked
            .contains(&(DRAGON_RAGE, MoveRestriction::Disabled))
    );
    let t = play(&mut b, side, chosen, SPLASH)?;
    assert_eq!(t.hits[0].movement, chosen);
    let user = t.after.active(side);
    assert_eq!(user.pp(WATER_GUN), 0);
    for m in [DRAGON_RAGE, WATER_GUN] {
        assert_eq!(user.pp_ups(m), ups);
        assert_eq!(b.party(side, 1)?.pp_ups(m), ups);
    }
    Ok(())
}

both_sides!(
    disabled_with_0_pp_ups_requires_struggle,
    no_choice(0, 0, STRUGGLE)
);
both_sides!(
    one_other_pp_with_0_pp_ups_prevents_struggle,
    no_choice(0, 1, WATER_GUN)
);
both_sides!(
    disabled_with_1_pp_ups_requires_struggle,
    no_choice(1, 0, STRUGGLE)
);
both_sides!(
    one_other_pp_with_1_pp_ups_prevents_struggle,
    no_choice(1, 1, WATER_GUN)
);
both_sides!(
    disabled_with_2_pp_ups_requires_struggle,
    no_choice(2, 0, STRUGGLE)
);
both_sides!(
    one_other_pp_with_2_pp_ups_prevents_struggle,
    no_choice(2, 1, WATER_GUN)
);
both_sides!(
    disabled_with_3_pp_ups_requires_struggle,
    no_choice(3, 0, STRUGGLE)
);
both_sides!(
    one_other_pp_with_3_pp_ups_prevents_struggle,
    no_choice(3, 1, WATER_GUN)
);

fn repeat(side: Side, first: Move, reply: Move, disabled: Move, count: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TACKLE, WATER_GUN]),
        mon(SNORLAX, [SPLASH, DISABLE]),
    )?;
    if first == DISABLE {
        b.roll_for(DISABLE_TIME, 3);
    }
    play(&mut b, side, TACKLE, first)?;
    if first != DISABLE {
        b.roll_for(DISABLE_TIME, 3);
    }
    let t = play(&mut b, side, WATER_GUN, reply)?;
    assert_eq!(t.after.active(side).disabled_move, Some(disabled));
    assert_eq!(t.after.active(side).disable_turns, count);
    Ok(())
}

both_sides!(
    disable_cannot_replace_an_existing_restriction,
    repeat(DISABLE, DISABLE, TACKLE, 3)
);
both_sides!(
    a_first_disable_blocks_the_second_move,
    repeat(SPLASH, DISABLE, WATER_GUN, 4)
);
both_sides!(
    a_different_move_does_not_clear_disable,
    repeat(DISABLE, SPLASH, TACKLE, 3)
);

fn duration(side: Side, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH, TACKLE]),
        mon(MEW, [SPLASH, DISABLE]),
    )?;
    play(&mut b, side, TACKLE, SPLASH)?;
    let t = play(b.roll_for(DISABLE_TIME, roll), side, TACKLE, DISABLE)?;
    assert!(t.hits.is_empty());
    let turns = t.after.active(side).disable_turns;
    if crate::GEN == 2 {
        assert_eq!(turns, roll);
    } else {
        // Gen III spends the first of two to five turns on application.
        // Check the remaining range without requiring a specific RNG mapping.
        assert_eq!(turns, turns.clamp(1, 4));
    }
    for left in (1..=turns).rev() {
        let user = b.state().active(side);
        assert_eq!(user.disabled_move, Some(TACKLE));
        assert_eq!(user.disable_turns, left);
        assert!(b.check_action(side, TACKLE).is_err());
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    assert_eq!(b.state().active(side).disabled_move, None);
    assert_eq!(play(&mut b, side, TACKLE, SPLASH)?.hits.len(), 1);
    Ok(())
}

both_sides!(disable_duration_roll_1, duration(1));
both_sides!(disable_duration_roll_2, duration(2));
both_sides!(disable_duration_roll_3, duration(3));
both_sides!(disable_duration_roll_4, duration(4));
both_sides!(
    disable_duration_roll_5,
    duration(5),
    ignore_gen3 = "Disable still uses the Crystal duration range. See docs/regressions.md."
);
both_sides!(
    disable_duration_roll_6,
    duration(6),
    ignore_gen3 = "Disable still uses the Crystal duration range. See docs/regressions.md."
);
both_sides!(
    disable_duration_roll_7,
    duration(7),
    ignore_gen3 = "Disable still uses the Crystal duration range. See docs/regressions.md."
);
