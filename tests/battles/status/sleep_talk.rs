use super::*;

// Dig and Fly leave Swords Dance as the only callable move. Let the
// game reject unusable slots rather than selecting the answer for it.
fn selection(side: Side, moves: &[Move]) -> Result<()> {
    let user = mon(EEVEE, moves).status(Sleep(3));
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SLEEP_TALK, SPLASH)?;
    let after = t.after.active(side);
    let before = t.before.active(side);
    assert_eq!(after.stage(Attack), 2);
    assert_eq!(after.status, Sleep(2));
    assert_eq!(after.pp(SLEEP_TALK), before.pp(SLEEP_TALK) - 1);
    assert_eq!(after.pp(SWORDS_DANCE), before.pp(SWORDS_DANCE));
    assert!(!after.charging());
    Ok(())
}

both_sides!(
    two_moves_talk_in_1_dance_in_2,
    selection(&[SLEEP_TALK, SWORDS_DANCE])
);

both_sides!(
    two_moves_talk_in_2_dance_in_1,
    selection(&[SWORDS_DANCE, SLEEP_TALK])
);

both_sides!(
    three_moves_talk_in_1_dance_in_2,
    selection(&[SLEEP_TALK, SWORDS_DANCE, DIG])
);

both_sides!(
    three_moves_talk_in_1_dance_in_3,
    selection(&[SLEEP_TALK, DIG, SWORDS_DANCE])
);

both_sides!(
    three_moves_talk_in_2_dance_in_1,
    selection(&[SWORDS_DANCE, SLEEP_TALK, DIG])
);

both_sides!(
    three_moves_talk_in_2_dance_in_3,
    selection(&[DIG, SLEEP_TALK, SWORDS_DANCE])
);

both_sides!(
    three_moves_talk_in_3_dance_in_1,
    selection(&[SWORDS_DANCE, DIG, SLEEP_TALK])
);

both_sides!(
    three_moves_talk_in_3_dance_in_2,
    selection(&[DIG, SWORDS_DANCE, SLEEP_TALK])
);

both_sides!(
    four_moves_talk_in_1_dance_in_2,
    selection(&[SLEEP_TALK, SWORDS_DANCE, DIG, FLY])
);

both_sides!(
    four_moves_talk_in_1_dance_in_3,
    selection(&[SLEEP_TALK, DIG, SWORDS_DANCE, FLY])
);

both_sides!(
    four_moves_talk_in_1_dance_in_4,
    selection(&[SLEEP_TALK, DIG, FLY, SWORDS_DANCE])
);

both_sides!(
    four_moves_talk_in_2_dance_in_1,
    selection(&[SWORDS_DANCE, SLEEP_TALK, DIG, FLY])
);

both_sides!(
    four_moves_talk_in_2_dance_in_3,
    selection(&[DIG, SLEEP_TALK, SWORDS_DANCE, FLY])
);

both_sides!(
    four_moves_talk_in_2_dance_in_4,
    selection(&[DIG, SLEEP_TALK, FLY, SWORDS_DANCE])
);

both_sides!(
    four_moves_talk_in_3_dance_in_1,
    selection(&[SWORDS_DANCE, DIG, SLEEP_TALK, FLY])
);

both_sides!(
    four_moves_talk_in_3_dance_in_2,
    selection(&[DIG, SWORDS_DANCE, SLEEP_TALK, FLY])
);

both_sides!(
    four_moves_talk_in_3_dance_in_4,
    selection(&[DIG, FLY, SLEEP_TALK, SWORDS_DANCE])
);

both_sides!(
    four_moves_talk_in_4_dance_in_1,
    selection(&[SWORDS_DANCE, DIG, FLY, SLEEP_TALK])
);

both_sides!(
    four_moves_talk_in_4_dance_in_2,
    selection(&[DIG, SWORDS_DANCE, FLY, SLEEP_TALK])
);

both_sides!(
    four_moves_talk_in_4_dance_in_3,
    selection(&[DIG, FLY, SWORDS_DANCE, SLEEP_TALK])
);

fn called(side: Side, movement: Move, pp: u8, start: Status, stage: i8) -> Result<()> {
    let user = mon(EEVEE, [SLEEP_TALK, movement])
        .status(start)
        .pp(movement, pp);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SLEEP_TALK, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.stage(Attack), stage);
    assert_eq!(after.pp(movement), pp);
    assert_eq!(
        after.pp(SLEEP_TALK),
        t.before.active(side).pp(SLEEP_TALK) - 1
    );
    assert!(!after.charging());
    assert!(!after.biding());
    Ok(())
}
both_sides!(
    zero_pp_depends_on_generation,
    called(
        SWORDS_DANCE,
        0,
        Sleep(3),
        if crate::GEN == 2 { 2 } else { 0 }
    ),
    ignore_gen3 = "Sleep Talk can call a depleted move on Gen3. See docs/regressions.md."
);
both_sides!(
    called_move_keeps_one_pp,
    called(SWORDS_DANCE, 1, Sleep(3), 2)
);
both_sides!(
    called_move_keeps_ten_pp,
    called(SWORDS_DANCE, 10, Sleep(3), 2)
);
both_sides!(
    sleep_talk_fails_on_the_wake_turn,
    called(SWORDS_DANCE, 10, Sleep(1), 0)
);
both_sides!(
    sleep_talk_fails_while_awake,
    called(SWORDS_DANCE, 10, Healthy, 0)
);

fn excluded(side: Side, excluded: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SLEEP_TALK, excluded, SWORDS_DANCE]).status(Sleep(3)),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(
        b.roll_for("BattleCommand_SleepTalk.sample_move", 1)
            .optional_roll_for("BattleCommand_SleepTalk.sample_move", 2),
        side,
        SLEEP_TALK,
        SPLASH,
    )?;
    assert_eq!(t.after.active(side).stage(Attack), 2);
    assert_eq!(
        t.after.active(side).pp(excluded),
        t.before.active(side).pp(excluded)
    );
    Ok(())
}

both_sides!(dig_is_skipped, excluded(DIG));

both_sides!(fly_is_skipped, excluded(FLY));

both_sides!(solarbeam_is_skipped, excluded(SOLARBEAM));

both_sides!(razor_wind_is_skipped, excluded(RAZOR_WIND));

both_sides!(sky_attack_is_skipped, excluded(SKY_ATTACK));

both_sides!(skull_bash_is_skipped, excluded(SKULL_BASH));

both_sides!(bide_is_skipped, excluded(BIDE));

gen3_only! {
    both_sides!(dive_is_skipped, excluded(DIVE));
    both_sides!(
        bounce_is_skipped,
        excluded(BOUNCE),
        ignore_both = "The selection filter accepts this Gen3 move. See docs/regressions.md."
    );
    both_sides!(
        focus_punch_is_skipped,
        excluded(FOCUS_PUNCH),
        ignore_both = "The selection filter accepts this Gen3 move. See docs/regressions.md."
    );
}
