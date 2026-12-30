use super::*;
use item::{MYSTERYBERRY, NO_ITEM};

fn user() -> Mon {
    mon(SMEARGLE, [TACKLE, SKETCH, SPLASH])
        .pp(TACKLE, 9)
        .pp_ups(TACKLE, 1)
}

fn target() -> Mon {
    mon(JOLTEON, [GROWL, SPLASH]).pp(GROWL, 1).pp_ups(GROWL, 2)
}

fn learns(side: Side, choice: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(
        t.after.active(side).moves,
        [TACKLE, expected, SPLASH, NO_MOVE]
    );
    Ok(())
}

fn full_pp(side: Side, pp: u8) -> Result<()> {
    let model = mon(JOLTEON, [GROWL, SPLASH]).pp(GROWL, pp).pp_ups(GROWL, 2);
    let mut b = battle(side, user(), model)?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    assert_eq!(t.after.active(side.other()).pp(GROWL), pp - 1);
    let a = t.after.active(side);
    assert_eq!(a.moves[1], GROWL);
    assert_eq!(a.pp(GROWL), 40);
    assert_eq!(a.pp_ups(GROWL), 0);
    Ok(())
}

fn adjacent(side: Side, choice: Move) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    let a = t.after.active(side);
    let p = b.party(side, 1)?;
    for movement in [TACKLE, SPLASH] {
        let initial = t.before.active(side);
        assert_eq!(a.pp(movement), initial.pp(movement));
        assert_eq!(p.pp(movement), initial.pp(movement));
        assert_eq!(a.pp_ups(movement), initial.pp_ups(movement));
        assert_eq!(p.pp_ups(movement), initial.pp_ups(movement));
    }
    Ok(())
}

fn record(side: Side, choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, SKETCH, choice)?;
    let p = b.party(side, 1)?;
    assert_eq!(p.moves, [TACKLE, movement, SPLASH, NO_MOVE]);
    assert_eq!(p.pp(movement), pp);
    assert_eq!(p.pp_ups(movement), 0);
    Ok(())
}

fn return_to_field(side: Side, choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = battle(side, [user(), mon(ONIX, [SPLASH])], target())?;
    play(&mut b, side, SKETCH, choice)?;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    let a = t.after.active(side);
    assert_eq!(a.moves, [TACKLE, movement, SPLASH, NO_MOVE]);
    assert_eq!(a.pp(movement), pp);
    assert_eq!(a.pp(TACKLE), 9);
    assert_eq!(a.pp_ups(TACKLE), 1);
    Ok(())
}

fn use_move(side: Side, choice: Move, usable: bool) -> Result<()> {
    let mut b = battle(side, user(), target())?;
    play(&mut b, side, SKETCH, choice)?;
    assert_eq!(
        b.fight_menu(side)?.actions.contains(&Action::Move(GROWL)),
        usable
    );
    if usable {
        b.optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255);
        let t = play(&mut b, side, GROWL, SPLASH)?;
        assert_eq!(t.after.active(side.other()).stage(Attack), -1);
        assert_eq!(b.party(side, 1)?.pp(GROWL), 39);
    } else {
        assert!(b.check_action(side, GROWL).is_err());
    }
    Ok(())
}

fn slot_four(side: Side, last: Move, expected: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(SMEARGLE, [SPLASH, TACKLE, last, SKETCH]),
        target(),
    )?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    let moves = [SPLASH, TACKLE, last, expected];
    assert_eq!(t.after.active(side).moves, moves);
    assert_eq!(b.party(side, 1)?.moves, moves);
    Ok(())
}

fn struggle(side: Side, pp: u8, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [GROWL]).pp(GROWL, pp))?;
    let t = play(&mut b, side, SKETCH, if pp == 0 { STRUGGLE } else { GROWL })?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

fn response(side: Side, action: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [action]))?;
    if action == METRONOME {
        b.metronome([SWORDS_DANCE]);
    }
    let t = copy_move(&mut b, side, 1, SKETCH, action, expected)?;
    assert_eq!(t.first, side.other());
    let target = t.after_first.active(side.other());
    if matches!(action, METRONOME | SWORDS_DANCE) {
        assert_eq!(target.stage(Attack), 2);
    }
    if matches!(
        action,
        FLY | DIG | DIVE | SOLARBEAM | SKY_ATTACK | SKULL_BASH | RAZOR_WIND
    ) {
        assert!(target.charging());
    }
    assert_eq!(b.party(side, 1)?.moves[1], expected);
    Ok(())
}

fn berry(side: Side, choice: Move, expected: Item) -> Result<()> {
    let mut b = battle(side, user().item(MYSTERYBERRY), target())?;
    let t = play(&mut b, side, SKETCH, choice)?;
    let movement = if choice == SPLASH { SKETCH } else { GROWL };
    let pp = if movement == SKETCH { 1 } else { 40 };
    assert_eq!(t.after.active(side).pp(movement), pp);
    assert_eq!(b.party(side, 1)?.pp(movement), pp);
    held(&b, side, expected)
}

fn transformed(side: Side, copy: bool, expected: Move) -> Result<()> {
    let fish = mon(MAGIKARP, [SPLASH, SKETCH]);
    let user = if copy {
        mon(DITTO, [TRANSFORM])
    } else {
        fish.clone()
    };
    let mut b = battle(side, user, [fish, target()])?;
    play(&mut b, side, if copy { TRANSFORM } else { SPLASH }, SPLASH)?;
    play(&mut b, side, SPLASH, switch(2))?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.before.active(side).transformed(), copy);
    assert_eq!(t.after.active(side).moves[1], expected);
    assert_eq!(
        b.party(side, 1)?.moves[1],
        if copy { NO_MOVE } else { expected }
    );
    Ok(())
}

fn first(side: Side, level: u8, expected: Move) -> Result<()> {
    let mut b = battle(side, user().level(level), target())?;
    let t = play(&mut b, side, SKETCH, GROWL)?;
    assert_eq!(t.first == side, level == 100);
    assert_eq!(t.after.active(side).moves[1], expected);
    Ok(())
}

fn victory(choice: Move, movement: Move, pp: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(SMEARGLE, [SKETCH, SPLASH, QUICK_ATTACK]),
        target().hp(1),
    )?;
    b.turn(SKETCH, choice)?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    let p = b.party(Player, 1)?;
    assert_eq!(p.moves[0], movement);
    assert_eq!(p.pp(movement), pp);
    Ok(())
}

#[test]
fn a_trainer_victory_keeps_the_learned_move() -> Result<()> {
    victory(GROWL, GROWL, 40)
}

#[test]
fn a_trainer_victory_keeps_the_spent_sketch_after_a_duplicate() -> Result<()> {
    victory(SPLASH, SKETCH, 0)
}

both_sides!(replaces_only_the_sketch_slot, learns(GROWL, GROWL));
both_sides!(cannot_duplicate_a_known_move, learns(SPLASH, SKETCH));
both_sides!(last_pp_gives_a_full_move_without_pp_ups, full_pp(1));
both_sides!(extra_pp_does_not_increase_the_new_maximum, full_pp(50));
both_sides!(a_new_move_preserves_adjacent_pp, adjacent(GROWL));
both_sides!(a_duplicate_preserves_adjacent_pp, adjacent(SPLASH));
both_sides!(
    the_party_learns_growl_with_full_pp,
    record(GROWL, GROWL, 40)
);
both_sides!(
    the_party_keeps_an_empty_sketch_after_a_duplicate,
    record(SPLASH, SKETCH, 0)
);
both_sides!(
    a_switch_keeps_the_new_move,
    return_to_field(GROWL, GROWL, 40)
);
both_sides!(
    a_switch_keeps_the_spent_sketch,
    return_to_field(SPLASH, SKETCH, 0)
);
both_sides!(the_new_move_works_next_turn, use_move(GROWL, true));
both_sides!(a_duplicate_does_not_enable_growl, use_move(SPLASH, false));
both_sides!(can_replace_slot_four, slot_four(HARDEN, GROWL));
both_sides!(
    slot_three_can_block_a_duplicate_in_slot_four,
    slot_four(GROWL, SKETCH)
);
both_sides!(cannot_learn_struggle, struggle(0, SKETCH));
both_sides!(can_learn_the_last_available_growl, struggle(1, GROWL));
both_sides!(
    a_duplicate_uses_mysteryberry_to_restore_sketch,
    berry(SPLASH, NO_ITEM)
);
both_sides!(
    learning_a_move_keeps_mysteryberry,
    berry(GROWL, MYSTERYBERRY)
);
both_sides!(
    a_transformed_user_cannot_learn_growl,
    transformed(true, SKETCH)
);
both_sides!(
    the_same_moves_allow_growl_without_transform,
    transformed(false, GROWL)
);
both_sides!(no_history_at_the_start, first(100, SKETCH));
both_sides!(a_faster_foe_supplies_history, first(50, GROWL));
both_sides!(
    cannot_copy_substitute_through_its_doll,
    response(SUBSTITUTE, SKETCH)
);
both_sides!(
    can_copy_protect_through_protection,
    response(PROTECT, PROTECT)
);
both_sides!(
    copies_swords_dance_when_selected_directly,
    response(SWORDS_DANCE, SWORDS_DANCE)
);
both_sides!(
    metronome_cannot_teach_swords_dance,
    response(METRONOME, SKETCH)
);
both_sides!(
    fly_as_the_first_action,
    response(FLY, if crate::GEN == 2 { FLY } else { SKETCH }),
    ignore_gen3 = "Sketch reads a charging move before it is announced. See docs/regressions.md."
);
both_sides!(
    dig_as_the_first_action,
    response(DIG, if crate::GEN == 2 { DIG } else { SKETCH }),
    ignore_gen3 = "Sketch reads a charging move before it is announced. See docs/regressions.md."
);
both_sides!(
    solarbeam_as_the_first_action,
    response(SOLARBEAM, if crate::GEN == 2 { SOLARBEAM } else { SKETCH }),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(cannot_copy_transform, response(TRANSFORM, SKETCH));
both_sides!(cannot_copy_mimic, response(MIMIC, SKETCH));
both_sides!(
    sleep_talk_depends_on_generation,
    response(
        SLEEP_TALK,
        if crate::GEN == 2 { SKETCH } else { SLEEP_TALK }
    ),
    ignore_gen3 = "The last printed move was cleared before Sketch. See docs/regressions.md."
);
both_sides!(
    mirror_move_depends_on_generation,
    response(
        MIRROR_MOVE,
        if crate::GEN == 2 { SKETCH } else { MIRROR_MOVE }
    ),
    ignore_gen3 = "The last printed move was cleared before Sketch. See docs/regressions.md."
);

gen3_only! {
    both_sides!(
        cannot_copy_a_diving_target,
        response(DIVE, SKETCH),
        ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
    );

    // The move indexes share a low byte. The learned move must survive
    // conversion, a switch, and execution with its own base PP.
    fn word(side: Side, original: Move, movement: Move, pp: u8) -> Result<()> {
        let user = mon(SMEARGLE, [original, SKETCH, SPLASH]);
        let mut b = battle(
            side,
            [user, mon(ONIX, [SPLASH])],
            mon(JOLTEON, [movement, SPLASH]).level(40),
        )?;
        let t = play(&mut b, side, SKETCH, movement)?;
        assert_eq!(t.first, side.other());
        assert_eq!(t.after.active(side).moves[1], movement);
        let record = b.party(side, 1)?;
        assert_eq!(record.moves, [original, movement, SPLASH, NO_MOVE]);
        assert_eq!(record.pp(movement), pp);
        play(&mut b, side, switch(2), SPLASH)?;
        play(&mut b, side, switch(1), SPLASH)?;
        let t = play(&mut b, side, movement, SPLASH)?;
        assert_eq!(t.hits[0].movement, movement);
        assert_eq!(b.party(side, 1)?.pp(movement), pp - 1);
        Ok(())
    }
    both_sides!(learns_heat_wave_beside_pound, word(POUND, HEAT_WAVE, 10));
    both_sides!(learns_pound_beside_heat_wave, word(HEAT_WAVE, POUND, 35));
    both_sides!(
        learns_water_pulse_beside_psychic,
        word(PSYCHIC_M, WATER_PULSE, 20)
    );
    both_sides!(
        learns_psychic_beside_water_pulse,
        word(WATER_PULSE, PSYCHIC_M, 10)
    );
}

fn release(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [movement]).level(40))?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.after.active(side.other()).charging());
    let t = copy_move(&mut b, side, 1, SKETCH, Continue, movement)?;
    assert_eq!(t.first, side.other());
    assert!(!t.after_first.active(side.other()).charging());
    assert_eq!(b.party(side, 1)?.moves[1], movement);
    Ok(())
}

fn previous(side: Side, movement: Move, initial: Move, expected: Move) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [movement, initial]))?;
    play(&mut b, side, SPLASH, initial)?;
    let t = copy_move(&mut b, side, 1, SKETCH, movement, expected)?;
    assert!(t.after_first.active(side.other()).charging());
    assert_eq!(b.party(side, 1)?.moves[1], expected);
    Ok(())
}
both_sides!(learns_solarbeam_at_release, release(SOLARBEAM));
both_sides!(learns_razor_wind_at_release, release(RAZOR_WIND));
both_sides!(learns_fly_at_release, release(FLY));
both_sides!(learns_dig_at_release, release(DIG));
both_sides!(learns_skull_bash_at_release, release(SKULL_BASH));
both_sides!(learns_sky_attack_at_release, release(SKY_ATTACK));
both_sides!(
    razor_wind_as_the_first_action,
    response(
        RAZOR_WIND,
        if crate::GEN == 2 { RAZOR_WIND } else { SKETCH }
    ),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(
    sky_attack_as_the_first_action,
    response(
        SKY_ATTACK,
        if crate::GEN == 2 { SKY_ATTACK } else { SKETCH }
    ),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(
    skull_bash_as_the_first_action,
    response(
        SKULL_BASH,
        if crate::GEN == 2 { SKULL_BASH } else { SKETCH }
    ),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(
    solarbeam_after_growl,
    previous(
        SOLARBEAM,
        GROWL,
        if crate::GEN == 2 { SOLARBEAM } else { GROWL }
    ),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(
    solarbeam_after_harden,
    previous(
        SOLARBEAM,
        HARDEN,
        if crate::GEN == 2 { SOLARBEAM } else { HARDEN }
    ),
    ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
);
both_sides!(
    fly_after_growl,
    previous(FLY, GROWL, if crate::GEN == 2 { FLY } else { GROWL }),
    ignore_gen3 = "Sketch reads a charging move before it is announced. See docs/regressions.md."
);
both_sides!(
    fly_after_harden,
    previous(FLY, HARDEN, if crate::GEN == 2 { FLY } else { HARDEN }),
    ignore_gen3 = "Sketch reads a charging move before it is announced. See docs/regressions.md."
);

gen3_only! {
    both_sides!(learns_dive_at_release, release(DIVE));
    both_sides!(
        dive_after_growl,
        previous(DIVE, GROWL, GROWL),
        ignore_gen3 = "Sketch reads an invalid move ID during the charge. See docs/regressions.md."
    );
}

both_sides!(
    a_transformed_target_using_growl,
    transformed_target(SKETCH, TRANSFORM, GROWL)
);
both_sides!(
    an_untransformed_target_using_growl,
    transformed_target(SKETCH, SPLASH, GROWL)
);
