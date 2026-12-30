use super::*;

// The sleeper acts before the move that puts it to sleep. Count only
// turns on which sleep actually prevents the selected move.
fn duration(side: Side, movement: Move, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(DODRIO, [SPLASH, SWORDS_DANCE]),
        mon(MACHOP, [movement, SPLASH]),
    )?;
    let t = play(b.roll_for(DURATION, roll), side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    t.messages.assert_has("FellAsleepText");
    let Sleep(ticks) = t.after.active(side).status else {
        panic!("expected sleep")
    };
    let max = if crate::GEN == 2 { 7 } else { 5 };
    assert_eq!(ticks, ticks.clamp(2, max));
    if crate::GEN == 2 {
        assert_eq!(ticks, roll + 1);
    }
    check_wake(&mut b, side, ticks - 1)
}

fn check_wake(b: &mut Battle, side: Side, blocked: u8) -> Result<()> {
    for n in (1..=blocked).rev() {
        let t = play(b, side, SWORDS_DANCE, SPLASH)?;
        t.messages.assert_has("FastAsleepText");
        let user = t.after.active(side);
        assert_eq!(user.status, Sleep(n));
        assert_eq!(
            user.pp(SWORDS_DANCE),
            t.before.active(side).pp(SWORDS_DANCE)
        );
        assert_eq!(user.stage(Attack), 0);
    }
    let t = play(b, side, SWORDS_DANCE, SPLASH)?;
    t.messages.assert_order(&["WokeUpText", "UsedMoveText"]);
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), 2);
    assert_eq!(user.status, Healthy);
    assert_eq!(
        user.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - 1
    );
    Ok(())
}

both_sides!(sing_on_duration_roll_1, duration(SING, 1));
both_sides!(sing_on_duration_roll_2, duration(SING, 2));
both_sides!(sing_on_duration_roll_3, duration(SING, 3));
both_sides!(sing_on_duration_roll_4, duration(SING, 4));
both_sides!(
    sing_on_duration_roll_5,
    duration(SING, 5),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);
both_sides!(
    sing_on_duration_roll_6,
    duration(SING, 6),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);

both_sides!(sleep_powder_on_duration_roll_1, duration(SLEEP_POWDER, 1));
both_sides!(sleep_powder_on_duration_roll_2, duration(SLEEP_POWDER, 2));
both_sides!(sleep_powder_on_duration_roll_3, duration(SLEEP_POWDER, 3));
both_sides!(sleep_powder_on_duration_roll_4, duration(SLEEP_POWDER, 4));
both_sides!(
    sleep_powder_on_duration_roll_5,
    duration(SLEEP_POWDER, 5),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);
both_sides!(
    sleep_powder_on_duration_roll_6,
    duration(SLEEP_POWDER, 6),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);

both_sides!(hypnosis_on_duration_roll_1, duration(HYPNOSIS, 1));
both_sides!(hypnosis_on_duration_roll_2, duration(HYPNOSIS, 2));
both_sides!(hypnosis_on_duration_roll_3, duration(HYPNOSIS, 3));
both_sides!(hypnosis_on_duration_roll_4, duration(HYPNOSIS, 4));
both_sides!(
    hypnosis_on_duration_roll_5,
    duration(HYPNOSIS, 5),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);
both_sides!(
    hypnosis_on_duration_roll_6,
    duration(HYPNOSIS, 6),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);

both_sides!(spore_on_duration_roll_1, duration(SPORE, 1));
both_sides!(spore_on_duration_roll_2, duration(SPORE, 2));
both_sides!(spore_on_duration_roll_3, duration(SPORE, 3));
both_sides!(spore_on_duration_roll_4, duration(SPORE, 4));
both_sides!(
    spore_on_duration_roll_5,
    duration(SPORE, 5),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);
both_sides!(
    spore_on_duration_roll_6,
    duration(SPORE, 6),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);

both_sides!(lovely_kiss_on_duration_roll_1, duration(LOVELY_KISS, 1));
both_sides!(lovely_kiss_on_duration_roll_2, duration(LOVELY_KISS, 2));
both_sides!(lovely_kiss_on_duration_roll_3, duration(LOVELY_KISS, 3));
both_sides!(lovely_kiss_on_duration_roll_4, duration(LOVELY_KISS, 4));
both_sides!(
    lovely_kiss_on_duration_roll_5,
    duration(LOVELY_KISS, 5),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);
both_sides!(
    lovely_kiss_on_duration_roll_6,
    duration(LOVELY_KISS, 6),
    ignore_gen3 = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
);

gen3_only! {
    both_sides!(grasswhistle_on_duration_roll_1, duration(GRASSWHISTLE, 1));
    both_sides!(grasswhistle_on_duration_roll_2, duration(GRASSWHISTLE, 2));
    both_sides!(grasswhistle_on_duration_roll_3, duration(GRASSWHISTLE, 3));
    both_sides!(grasswhistle_on_duration_roll_4, duration(GRASSWHISTLE, 4));
    both_sides!(
        grasswhistle_on_duration_roll_5,
        duration(GRASSWHISTLE, 5),
        ignore_both = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
    );
    both_sides!(
        grasswhistle_on_duration_roll_6,
        duration(GRASSWHISTLE, 6),
        ignore_both = "Gen3 keeps the Core sleep duration range. See docs/regressions.md."
    );
}

fn rest(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(DODRIO, [REST, SWORDS_DANCE]).hp(10),
        mon(MACHOP, [SPLASH]),
    )?;
    let t = play(&mut b, side, REST, SPLASH)?;
    assert_eq!(t.after.active(side).status, Sleep(3));
    check_wake(&mut b, side, 2)
}
both_sides!(rest_blocks_two_turns, rest());

fn asleep(side: Side, ticks: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(DODRIO, [SWORDS_DANCE]).status(Sleep(ticks)),
        mon(MACHOP, [SPLASH]),
    )?;
    check_wake(&mut b, side, ticks - 1)
}
both_sides!(sleeping_user_does_not_spend_pp, asleep(2));
both_sides!(sleep_counter_expires_on_last_tick, asleep(1));
both_sides!(sleep_decreases_by_one_turn, asleep(4));

fn bench(side: Side, ticks: u8) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(DODRIO, [SWORDS_DANCE]).status(Sleep(ticks)),
            mon(EEVEE, [SPLASH]),
        ],
        mon(MACHOP, [SPLASH]),
    )?;
    play(&mut b, side, switch(2), SPLASH)?;
    play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(b.party(side, 1)?.status, Sleep(ticks));
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.after.active(side).status, Sleep(ticks));
    check_wake(&mut b, side, ticks - 1)
}
both_sides!(bench_preserves_three_ticks, bench(3));
both_sides!(bench_preserves_two_ticks, bench(2));
both_sides!(bench_preserves_the_wake_turn, bench(1));

// In Gen3 a turn spent using a sleep-only move can be restored
// on switching out. Ordinary blocked attempts stay consumed.
fn spent(side: Side, selected: Move, remaining: u8) -> Result<()> {
    let lead = mon(MEW, [SNORE, SLEEP_TALK, SPLASH]).status(Sleep(4));
    let mut b = battle(side, [lead, mon(EEVEE, [SPLASH])], mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.optional_roll_for("BattleCommand_SleepTalk.sample_move", 2),
        side,
        selected,
        SPLASH,
    )?;
    assert_eq!(t.after.active(side).status, Sleep(3));
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.after.active(side).status, Sleep(remaining));
    Ok(())
}
both_sides!(switch_after_a_blocked_action, spent(SPLASH, 3));
both_sides!(
    switch_after_snore,
    spent(SNORE, if crate::GEN == 3 { 4 } else { 3 }),
    ignore_gen3 = "Gen3 retains the spent sleep tick across a switch. See docs/regressions.md."
);
both_sides!(
    switch_after_sleep_talk,
    spent(SLEEP_TALK, if crate::GEN == 3 { 4 } else { 3 }),
    ignore_gen3 = "Gen3 retains the spent sleep tick across a switch. See docs/regressions.md."
);
