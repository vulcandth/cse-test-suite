use super::*;

fn user() -> Mon {
    mon(CLEFAIRY, [TACKLE, MIMIC, SPLASH])
        .pp(TACKLE, 5)
        .pp_ups(TACKLE, 2)
        .pp(MIMIC, 4)
}

fn attempt(side: Side, choice: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [choice]))?;
    if choice == METRONOME {
        b.metronome([SWORDS_DANCE]);
    }
    let t = copy_move(&mut b, side, 1, MIMIC, choice, expected)?;
    assert_eq!(t.first, side.other());
    let a = t.after.active(side);
    assert_eq!(a.moves, [TACKLE, expected, SPLASH, NO_MOVE]);
    assert_eq!(a.remaining_pp[1], if expected == MIMIC { 3 } else { 5 });
    assert_eq!(a.pp(TACKLE), 5);
    assert_eq!(a.pp_ups(TACKLE), 2);
    let record = b.party(side, 1)?;
    assert_eq!(record.moves, [TACKLE, MIMIC, SPLASH, NO_MOVE]);
    assert_eq!(record.pp(MIMIC), 3);
    Ok(())
}

fn record(side: Side, slot: usize, movement: Move) -> Result<()> {
    let mut moves = [TACKLE, HARDEN, SPLASH, REST];
    moves[slot] = MIMIC;
    let user = mon(CLEFAIRY, moves).pp(MIMIC, 1);
    let mut b = battle(
        side,
        [user, mon(ONIX, [SPLASH])],
        mon(JOLTEON, [movement, SPLASH])
            .pp(movement, 1)
            .pp_ups(movement, 3),
    )?;
    let t = copy_move(&mut b, side, slot, MIMIC, movement, movement)?;
    assert_eq!(t.after.active(side.other()).pp(movement), 0);
    assert_eq!(t.after.active(side).pp(movement), 5);
    assert_eq!(t.after.active(side).pp_ups(movement), 0);
    assert!(
        b.fight_menu(side)?
            .actions
            .contains(&Action::Move(movement))
    );
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side).pp(movement), 4);
    let p = b.party(side, 1)?;
    assert_eq!(p.moves, moves);
    assert_eq!(p.pp(MIMIC), 0);
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.after.active(side).moves, moves);
    assert_eq!(t.after.active(side).pp(MIMIC), 0);
    assert!(b.check_action(side, movement).is_err());
    Ok(())
}

fn bonus(side: Side, ups: u8) -> Result<()> {
    let mut b = battle(side, user().pp_ups(MIMIC, ups), mon(JOLTEON, [GROWL]))?;
    let t = copy_move(&mut b, side, 1, MIMIC, GROWL, GROWL)?;
    let a = t.after.active(side);
    assert_eq!(a.pp(GROWL), 5);
    assert_eq!(a.pp_ups(GROWL), if crate::GEN == 2 { 0 } else { ups });
    let p = b.party(side, 1)?;
    assert_eq!(p.pp_ups(MIMIC), ups);
    assert_eq!(p.pp(MIMIC), 3);
    Ok(())
}

fn first(side: Side, level: u8, expected: Move) -> Result<()> {
    let mut b = battle(side, user().level(level), mon(JOLTEON, [HARDEN]).level(30))?;
    let t = copy_move(&mut b, side, 1, MIMIC, HARDEN, expected)?;
    assert_eq!(t.first == side, level == 100);
    Ok(())
}

fn depleted(side: Side, pp: u8, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [GROWL]).pp(GROWL, pp))?;
    copy_move(
        &mut b,
        side,
        1,
        MIMIC,
        if pp == 0 { STRUGGLE } else { GROWL },
        expected,
    )?;
    Ok(())
}

fn transformed(side: Side, copy: bool, expected: Move) -> Result<()> {
    let model = mon(CLEFAIRY, [SPLASH, MIMIC]);
    let user = if copy {
        mon(DITTO, [TRANSFORM])
    } else {
        model.clone()
    };
    let mut b = battle(side, user, [model, mon(JOLTEON, [GROWL])])?;
    play(&mut b, side, if copy { TRANSFORM } else { SPLASH }, SPLASH)?;
    play(&mut b, side, SPLASH, switch(2))?;
    let t = copy_move(&mut b, side, 1, MIMIC, GROWL, expected)?;
    assert_eq!(t.before.active(side).transformed(), copy);
    assert_eq!(
        b.party(side, 1)?.moves[1],
        if copy { NO_MOVE } else { MIMIC }
    );
    Ok(())
}

fn field(side: Side, setup: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [SPLASH, SUBSTITUTE, GROWL]))?;
    play(&mut b, side, SPLASH, setup)?;
    let t = copy_move(&mut b, side, 1, MIMIC, GROWL, expected)?;
    assert_eq!(
        t.before.active(side.other()).substitute_hp > 0,
        setup == SUBSTITUTE
    );
    Ok(())
}

both_sides!(before_the_opponents_first_action, first(100, MIMIC));
both_sides!(after_the_opponents_first_action, first(30, HARDEN));
both_sides!(cannot_copy_struggle, depleted(0, MIMIC));
both_sides!(can_copy_a_move_on_its_last_pp, depleted(1, GROWL));
both_sides!(mimic_without_pp_ups, bonus(0));
both_sides!(
    mimic_with_three_pp_ups,
    bonus(3),
    ignore_gen3 = "The temporary move loses the PP Ups on Mimic. See docs/regressions.md."
);
both_sides!(
    a_transformed_user,
    transformed(true, if crate::GEN == 2 { GROWL } else { MIMIC }),
    ignore_gen3 = "A transformed user can use Mimic. See docs/regressions.md."
);
both_sides!(an_untransformed_user, transformed(false, GROWL));
both_sides!(
    a_target_behind_a_substitute,
    field(SUBSTITUTE, if crate::GEN == 2 { GROWL } else { MIMIC }),
    ignore_gen3 = "Mimic succeeds through a substitute. See docs/regressions.md."
);
both_sides!(a_target_in_the_open, field(SPLASH, GROWL));
both_sides!(temporarily_replaces_slot_1, record(0, GROWL));
both_sides!(temporarily_replaces_slot_2, record(1, GROWL));
both_sides!(temporarily_replaces_slot_3, record(2, GROWL));
both_sides!(temporarily_replaces_slot_4, record(3, GROWL));
both_sides!(copies_a_new_move, attempt(GROWL, GROWL));
both_sides!(cannot_duplicate_a_known_move, attempt(TACKLE, MIMIC));
both_sides!(cannot_copy_another_mimic, attempt(MIMIC, MIMIC));
both_sides!(cannot_copy_sketch, attempt(SKETCH, MIMIC));
both_sides!(cannot_copy_transform, attempt(TRANSFORM, MIMIC));
both_sides!(
    cannot_copy_metronome_or_its_result,
    attempt(METRONOME, MIMIC)
);
both_sides!(
    copying_mirror_move,
    attempt(
        MIRROR_MOVE,
        if crate::GEN == 2 { MIMIC } else { MIRROR_MOVE }
    ),
    ignore_gen3 = "The target cleared its own move history. See docs/regressions.md."
);
both_sides!(
    copying_sleep_talk,
    attempt(SLEEP_TALK, if crate::GEN == 2 { MIMIC } else { SLEEP_TALK }),
    ignore_gen3 = "The target cleared its own move history. See docs/regressions.md."
);
both_sides!(protect_stops_mimic, attempt(PROTECT, MIMIC));
both_sides!(detect_stops_mimic, attempt(DETECT, MIMIC));
both_sides!(cannot_copy_a_flying_target, attempt(FLY, MIMIC));
both_sides!(cannot_copy_an_underground_target, attempt(DIG, MIMIC));
both_sides!(
    can_copy_a_visible_charge,
    attempt(SOLARBEAM, SOLARBEAM),
    ignore_gen3 = "Mimic reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(can_copy_a_failed_recovery, attempt(RECOVER, RECOVER));

gen3_only! {
    both_sides!(
        cannot_copy_a_diving_target,
        attempt(DIVE, MIMIC),
        ignore_gen3 = "Mimic reads an invalid move ID during the charge. See docs/regressions.md."
    );
    both_sides!(can_copy_water_pulse_into_slot_four, record(3, WATER_PULSE));
    both_sides!(
        can_copy_a_gen3_move_with_a_zero_low_byte,
        attempt(SWALLOW, SWALLOW)
    );
}

both_sides!(
    a_transformed_target_using_growl,
    transformed_target(
        MIMIC,
        TRANSFORM,
        if crate::GEN == 2 { GROWL } else { MIMIC }
    ),
    ignore_gen3 =
        "A transformed target allows copying. The references disagree. See docs/regressions.md."
);
both_sides!(
    an_untransformed_target_using_growl,
    transformed_target(MIMIC, SPLASH, GROWL)
);
