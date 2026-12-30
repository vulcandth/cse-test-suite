use super::*;

// CSE explicitly fixes the non-damaging checks for these two moves.
// Keep the target faster so it is already hidden at the time of use.
fn status(side: Side, setup: Move, aim: Move, movement: Move, expected: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [aim, movement]),
        mon(MEW, [SPLASH, setup]),
    )?;
    let aimed = play(&mut b, side, aim, SPLASH)?;
    assert_eq!(aimed.after.active(side.other()).locked_on(), aim != SPLASH);
    let t = play(&mut b, side, movement, setup)?;
    assert_eq!(t.first, side.other());
    let before = t.after_first.active(side.other());
    assert_eq!(before.airborne(), setup == FLY);
    assert_eq!(before.underground(), setup == DIG);
    assert_eq!(before.locked_on(), aim != SPLASH);
    let target = t.after.active(side.other());
    let user = t.after.active(side);
    let success = match movement {
        GROWL => target.stage(Attack) == -1,
        STRING_SHOT => target.stage(Speed) == -1,
        FORESIGHT => target.identified(),
        MEAN_LOOK | SPIDER_WEB => user.mean_look(),
        TRANSFORM => user.transformed(),
        _ => unreachable!(),
    };
    assert_eq!(success, expected);
    Ok(())
}

both_sides!(
    lock_on_allows_growl_during_fly,
    status(FLY, LOCK_ON, GROWL, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_growl_during_fly,
    status(FLY, MIND_READER, GROWL, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(no_growl_during_fly, status(FLY, SPLASH, GROWL, false));
both_sides!(
    lock_on_allows_string_shot_during_fly,
    status(FLY, LOCK_ON, STRING_SHOT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_string_shot_during_fly,
    status(FLY, MIND_READER, STRING_SHOT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    no_string_shot_during_fly,
    status(FLY, SPLASH, STRING_SHOT, false)
);
both_sides!(
    lock_on_allows_foresight_during_fly,
    status(FLY, LOCK_ON, FORESIGHT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_foresight_during_fly,
    status(FLY, MIND_READER, FORESIGHT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    no_foresight_during_fly,
    status(FLY, SPLASH, FORESIGHT, false)
);
both_sides!(
    lock_on_allows_mean_look_during_fly,
    status(FLY, LOCK_ON, MEAN_LOOK, true)
);
both_sides!(
    mind_reader_allows_mean_look_during_fly,
    status(FLY, MIND_READER, MEAN_LOOK, true)
);
both_sides!(
    no_mean_look_during_fly,
    status(FLY, SPLASH, MEAN_LOOK, false)
);
both_sides!(
    lock_on_allows_spider_web_during_fly,
    status(FLY, LOCK_ON, SPIDER_WEB, true)
);
both_sides!(
    mind_reader_allows_spider_web_during_fly,
    status(FLY, MIND_READER, SPIDER_WEB, true)
);
both_sides!(
    no_spider_web_during_fly,
    status(FLY, SPLASH, SPIDER_WEB, false)
);
both_sides!(
    lock_on_allows_transform_during_fly,
    status(FLY, LOCK_ON, TRANSFORM, true)
);
both_sides!(
    mind_reader_allows_transform_during_fly,
    status(FLY, MIND_READER, TRANSFORM, true)
);
both_sides!(
    no_transform_during_fly,
    status(FLY, SPLASH, TRANSFORM, false)
);
both_sides!(
    lock_on_allows_growl_during_dig,
    status(DIG, LOCK_ON, GROWL, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_growl_during_dig,
    status(DIG, MIND_READER, GROWL, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(no_growl_during_dig, status(DIG, SPLASH, GROWL, false));
both_sides!(
    lock_on_allows_string_shot_during_dig,
    status(DIG, LOCK_ON, STRING_SHOT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_string_shot_during_dig,
    status(DIG, MIND_READER, STRING_SHOT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    no_string_shot_during_dig,
    status(DIG, SPLASH, STRING_SHOT, false)
);
both_sides!(
    lock_on_allows_foresight_during_dig,
    status(DIG, LOCK_ON, FORESIGHT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    mind_reader_allows_foresight_during_dig,
    status(DIG, MIND_READER, FORESIGHT, true),
    ignore_both = "The hidden check runs after the lock has been spent. See docs/regressions.md."
);
both_sides!(
    no_foresight_during_dig,
    status(DIG, SPLASH, FORESIGHT, false)
);
both_sides!(
    lock_on_allows_mean_look_during_dig,
    status(DIG, LOCK_ON, MEAN_LOOK, true)
);
both_sides!(
    mind_reader_allows_mean_look_during_dig,
    status(DIG, MIND_READER, MEAN_LOOK, true)
);
both_sides!(
    no_mean_look_during_dig,
    status(DIG, SPLASH, MEAN_LOOK, false)
);
both_sides!(
    lock_on_allows_spider_web_during_dig,
    status(DIG, LOCK_ON, SPIDER_WEB, true)
);
both_sides!(
    mind_reader_allows_spider_web_during_dig,
    status(DIG, MIND_READER, SPIDER_WEB, true)
);
both_sides!(
    no_spider_web_during_dig,
    status(DIG, SPLASH, SPIDER_WEB, false)
);
both_sides!(
    lock_on_allows_transform_during_dig,
    status(DIG, LOCK_ON, TRANSFORM, true)
);
both_sides!(
    mind_reader_allows_transform_during_dig,
    status(DIG, MIND_READER, TRANSFORM, true)
);
both_sides!(
    no_transform_during_dig,
    status(DIG, SPLASH, TRANSFORM, false)
);

both_sides!(
    lock_on_before_growl_against_a_visible_target,
    status(HARDEN, LOCK_ON, GROWL, true)
);

both_sides!(
    mind_reader_before_growl_against_a_visible_target,
    status(HARDEN, MIND_READER, GROWL, true)
);

both_sides!(
    splash_before_growl_against_a_visible_target,
    status(HARDEN, SPLASH, GROWL, true)
);

both_sides!(
    lock_on_before_string_shot_against_a_visible_target,
    status(HARDEN, LOCK_ON, STRING_SHOT, true)
);

both_sides!(
    mind_reader_before_string_shot_against_a_visible_target,
    status(HARDEN, MIND_READER, STRING_SHOT, true)
);

both_sides!(
    splash_before_string_shot_against_a_visible_target,
    status(HARDEN, SPLASH, STRING_SHOT, true)
);

both_sides!(
    lock_on_before_foresight_against_a_visible_target,
    status(HARDEN, LOCK_ON, FORESIGHT, true)
);

both_sides!(
    mind_reader_before_foresight_against_a_visible_target,
    status(HARDEN, MIND_READER, FORESIGHT, true)
);

both_sides!(
    splash_before_foresight_against_a_visible_target,
    status(HARDEN, SPLASH, FORESIGHT, true)
);

both_sides!(
    lock_on_before_mean_look_against_a_visible_target,
    status(HARDEN, LOCK_ON, MEAN_LOOK, true)
);

both_sides!(
    mind_reader_before_mean_look_against_a_visible_target,
    status(HARDEN, MIND_READER, MEAN_LOOK, true)
);

both_sides!(
    splash_before_mean_look_against_a_visible_target,
    status(HARDEN, SPLASH, MEAN_LOOK, true)
);

both_sides!(
    lock_on_before_spider_web_against_a_visible_target,
    status(HARDEN, LOCK_ON, SPIDER_WEB, true)
);

both_sides!(
    mind_reader_before_spider_web_against_a_visible_target,
    status(HARDEN, MIND_READER, SPIDER_WEB, true)
);

both_sides!(
    splash_before_spider_web_against_a_visible_target,
    status(HARDEN, SPLASH, SPIDER_WEB, true)
);

both_sides!(
    lock_on_before_transform_against_a_visible_target,
    status(HARDEN, LOCK_ON, TRANSFORM, true)
);

both_sides!(
    mind_reader_before_transform_against_a_visible_target,
    status(HARDEN, MIND_READER, TRANSFORM, true)
);

both_sides!(
    splash_before_transform_against_a_visible_target,
    status(HARDEN, SPLASH, TRANSFORM, true)
);
