use super::*;

// A full moveset keeps invalid indexes independent of the empty-slot check.
fn user() -> Mon {
    mon(CLEFAIRY, [GROWL, METRONOME, AGILITY, SPLASH]).pp(METRONOME, 4)
}

fn draw(side: Side, candidate: Move, rejected: bool) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    b.metronome([candidate, SWORDS_DANCE]);
    let t = play(&mut b, side, METRONOME, SPLASH)?;
    let offered = [candidate.id(), SWORDS_DANCE.id()];
    assert_eq!(t.metronome_draws, offered[..if rejected { 2 } else { 1 }]);
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), if rejected { 2 } else { 0 });
    if candidate == DEFENSE_CURL {
        assert_eq!(user.stage(Defense), 1);
    }
    if candidate == SUBSTITUTE {
        assert!(user.substitute_hp > 0);
    }
    if candidate == TRANSFORM {
        assert!(user.transformed());
    }
    assert_eq!(b.party(side, 1)?.pp(METRONOME), 3);
    Ok(())
}

fn known(side: Side, slot: usize, movement: Move) -> Result<()> {
    let mut moves = [METRONOME, GROWL, SPLASH, AGILITY];
    moves.swap(0, (slot + 1) % 4);
    moves[slot] = movement;
    let mut b = battle(side, mon(CLEFAIRY, moves), mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.metronome([SWORDS_DANCE, DEFENSE_CURL]),
        side,
        METRONOME,
        SPLASH,
    )?;
    let user = t.after.active(side);
    let reroll = crate::GEN == 2 && movement == SWORDS_DANCE;
    assert_eq!(
        (user.stage(Attack), user.stage(Defense)),
        if reroll { (0, 1) } else { (2, 0) }
    );
    assert_eq!(t.metronome_draws.len(), if reroll { 2 } else { 1 });
    assert_eq!(user.pp(movement), t.before.active(side).pp(movement));
    assert_eq!(user.pp(METRONOME) + 1, t.before.active(side).pp(METRONOME));
    Ok(())
}

fn cost(side: Side, choice: Move, expected: u8) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.metronome([STRUGGLE, METRONOME, DEFENSE_CURL]),
        side,
        choice,
        SPLASH,
    )?;
    let calls = if choice == METRONOME { 3 } else { 0 };
    assert_eq!(t.metronome_draws.len(), calls);
    assert_eq!(t.after.active(side).pp(METRONOME), expected);
    assert_eq!(b.party(side, 1)?.pp(METRONOME), expected);
    Ok(())
}

fn hit(side: Side, movement: Move, recoil: u16) -> Result<()> {
    let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
    let t = play(b.metronome([movement]), side, METRONOME, SPLASH)?;
    assert_eq!(t.metronome_draws, [movement.id()]);
    let h = t.hits_by(side).next().unwrap();
    assert_eq!(h.movement, movement);
    assert!(h.damage() > 0);
    let lost = t.before.active(side).hp - t.after.active(side).hp;
    assert_eq!(lost, h.damage().checked_div(recoil).unwrap_or(0));
    assert_eq!(t.after.active(side).pp(METRONOME), 3);
    assert_eq!(b.party(side, 1)?.pp(METRONOME), 3);
    Ok(())
}
both_sides!(rejects_counter_and_tries_again, draw(COUNTER, true));
both_sides!(
    rejects_destiny_bond_and_tries_again,
    draw(DESTINY_BOND, true)
);
both_sides!(rejects_detect_and_tries_again, draw(DETECT, true));
both_sides!(rejects_endure_and_tries_again, draw(ENDURE, true));
both_sides!(rejects_metronome_and_tries_again, draw(METRONOME, true));
both_sides!(rejects_mimic_and_tries_again, draw(MIMIC, true));
both_sides!(rejects_mirror_coat_and_tries_again, draw(MIRROR_COAT, true));
both_sides!(rejects_protect_and_tries_again, draw(PROTECT, true));
both_sides!(rejects_sketch_and_tries_again, draw(SKETCH, true));
both_sides!(rejects_sleep_talk_and_tries_again, draw(SLEEP_TALK, true));
both_sides!(rejects_thief_and_tries_again, draw(THIEF, true));
both_sides!(rejects_struggle_and_tries_again, draw(STRUGGLE, true));
both_sides!(
    accepts_defense_curl_on_the_first_try,
    draw(DEFENSE_CURL, false)
);
both_sides!(accepts_transform_on_the_first_try, draw(TRANSFORM, false));
both_sides!(
    accepts_mirror_move_on_the_first_try,
    draw(MIRROR_MOVE, false)
);
both_sides!(accepts_snore_on_the_first_try, draw(SNORE, false));
both_sides!(
    swords_dance_is_known_in_slot_1,
    known(0, SWORDS_DANCE),
    ignore_gen3 = "Metronome skips a move the user knows. See docs/regressions.md."
);
both_sides!(
    swords_dance_is_absent_with_tackle_in_slot_1,
    known(0, TACKLE)
);
both_sides!(
    swords_dance_is_known_in_slot_2,
    known(1, SWORDS_DANCE),
    ignore_gen3 = "Metronome skips a move the user knows. See docs/regressions.md."
);
both_sides!(
    swords_dance_is_absent_with_tackle_in_slot_2,
    known(1, TACKLE)
);
both_sides!(
    swords_dance_is_known_in_slot_3,
    known(2, SWORDS_DANCE),
    ignore_gen3 = "Metronome skips a move the user knows. See docs/regressions.md."
);
both_sides!(
    swords_dance_is_absent_with_tackle_in_slot_3,
    known(2, TACKLE)
);
both_sides!(
    swords_dance_is_known_in_slot_4,
    known(3, SWORDS_DANCE),
    ignore_gen3 = "Metronome skips a move the user knows. See docs/regressions.md."
);
both_sides!(
    swords_dance_is_absent_with_tackle_in_slot_4,
    known(3, TACKLE)
);

both_sides!(two_rejections_still_cost_one_pp, cost(METRONOME, 3));
both_sides!(splash_does_not_spend_metronome_pp, cost(SPLASH, 4));
both_sides!(called_tackle_has_no_recoil, hit(TACKLE, 0));
both_sides!(called_take_down_costs_recoil, hit(TAKE_DOWN, 4));
both_sides!(
    called_double_edge_costs_recoil,
    hit(DOUBLE_EDGE, if crate::GEN == 2 { 4 } else { 3 }),
    ignore_gen3 = "Double-Edge still costs one quarter of damage. See docs/regressions.md."
);
both_sides!(can_call_the_first_move, hit(POUND, 0));
both_sides!(can_call_substitute, draw(SUBSTITUTE, false));
both_sides!(can_call_slash, hit(SLASH, 0));
both_sides!(can_call_beat_up, hit(BEAT_UP, 0));

core_only! {
    // CSE's first out-of-range move is also the first extension on Gen3.
    both_sides!(rejects_the_first_gen3_index, draw(FAKE_OUT, true));
}

gen3_only! {
    both_sides!(rejects_no_move_and_tries_again, draw(NO_MOVE, true));
    both_sides!(
        rejects_focus_punch_and_tries_again,
        draw(FOCUS_PUNCH, true),
        ignore_gen3 = "Metronome accepts a forbidden move. See docs/regressions.md."
    );
    both_sides!(
        rejects_trick_and_tries_again,
        draw(TRICK, true),
        ignore_gen3 = "Metronome accepts a forbidden move. See docs/regressions.md."
    );
    both_sides!(
        rejects_covet_and_tries_again,
        draw(COVET, true),
        ignore_gen3 = "Metronome accepts a forbidden move. See docs/regressions.md."
    );
    both_sides!(
        rejects_snatch_and_tries_again,
        draw(SNATCH, true),
        ignore_gen3 = "Metronome accepts a forbidden move. See docs/regressions.md."
    );
    both_sides!(accepts_assist_on_the_first_try, draw(ASSIST, false));
    both_sides!(
        accepts_nature_power_on_the_first_try,
        draw(NATURE_POWER, false)
    );
    both_sides!(accepts_magic_coat_on_the_first_try, draw(MAGIC_COAT, false));
    both_sides!(accepts_swallow_on_the_first_try, draw(SWALLOW, false));

    both_sides!(can_call_the_first_gen3_move, hit(FAKE_OUT, 0));
    both_sides!(can_call_move_257, hit(HEAT_WAVE, 0));
    both_sides!(can_call_move_350, hit(WATER_PULSE, 0));
    both_sides!(can_call_the_last_move, hit(PSYCHO_BOOST, 0));

    fn outside(side: Side, low: u8) -> Result<()> {
        let mut b = battle(side, user(), mon(SNORLAX, [SPLASH]))?;
        b.roll_for("ChooseRandomMove", 1)
            .roll_for("ChooseRandomMove", low)
            .metronome([SWORDS_DANCE]);
        let t = play(&mut b, side, METRONOME, SPLASH)?;
        assert_eq!(t.metronome_draws, [256 + u16::from(low), SWORDS_DANCE.id()]);
        assert_eq!(t.after.active(side).stage(Attack), 2);
        Ok(())
    }

    both_sides!(rejects_the_first_out_of_range_index, outside(97));
    both_sides!(rejects_the_largest_nine_bit_index, outside(255));
}
