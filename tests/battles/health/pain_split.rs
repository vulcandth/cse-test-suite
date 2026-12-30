use super::*;

fn share(side: Side, user: Mon, other: Mon) -> Result<()> {
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, PAIN_SPLIT, SPLASH)?;
    assert!(t.hits.is_empty());
    t.messages.assert_contains("SharedPainText");
    let mean = (t.before.player.hp + t.before.opponent.hp) / 2;
    for target in [Player, Opponent] {
        let a = t.before.active(target);
        assert_eq!(t.after.active(target).hp, mean.min(a.max_hp));
    }
    assert_eq!(
        t.after.active(side).pp(PAIN_SPLIT) + 1,
        t.before.active(side).pp(PAIN_SPLIT)
    );
    Ok(())
}

fn total(side: Side, a: u16, b: u16) -> Result<()> {
    share(
        side,
        mon(BLISSEY, [PAIN_SPLIT]).level(60).hp(a),
        mon(BLISSEY, [SPLASH]).level(60).hp(b),
    )
}
both_sides!(share_1_and_1_hp, total(1, 1));
both_sides!(share_1_and_254_hp, total(1, 254));
both_sides!(share_1_and_255_hp, total(1, 255));
both_sides!(share_255_and_2_hp, total(255, 2));
both_sides!(share_256_and_1_hp, total(256, 1));
both_sides!(share_257_and_254_hp, total(257, 254));
both_sides!(share_257_and_255_hp, total(257, 255));
both_sides!(share_256_and_257_hp, total(256, 257));
both_sides!(share_330_and_1_hp, total(330, 1));
both_sides!(share_1_and_330_hp, total(1, 330));
both_sides!(share_330_and_330_hp, total(330, 330));

fn cap(side: Side, user: bool, large_hp: u16) -> Result<()> {
    let small = |m| mon(MAGIKARP, [m]).level(5).hp(1);
    let large = |m| mon(SNORLAX, [m]).hp(large_hp);
    if user {
        share(side, small(PAIN_SPLIT), large(SPLASH))
    } else {
        share(side, large(PAIN_SPLIT), small(SPLASH))
    }
}
both_sides!(user_below_max, cap(true, 33));
both_sides!(user_at_max, cap(true, 35));
both_sides!(user_above_max, cap(true, 37));
both_sides!(user_far_above_max, cap(true, 231));
both_sides!(target_below_max, cap(false, 33));
both_sides!(target_at_max, cap(false, 35));
both_sides!(target_above_max, cap(false, 37));
both_sides!(target_far_above_max, cap(false, 231));

fn guard(side: Side, setup: Move, success: bool) -> Result<()> {
    let mut b = battle(side, mon(SNORLAX, [PAIN_SPLIT]).hp(20), mon(MEW, [setup]))?;
    let t = play(&mut b, side, PAIN_SPLIT, setup)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits.is_empty());
    let a = t.after_first.active(side.other());
    assert_eq!(
        t.after.active(side.other()).hp,
        if success { 97 } else { a.hp }
    );
    assert_eq!(t.after.active(side).hp, if success { 97 } else { 20 });
    assert_eq!(t.after.active(side.other()).substitute_hp, a.substitute_hp);
    Ok(())
}
both_sides!(pain_split_during_splash, guard(SPLASH, true));
both_sides!(pain_split_during_endure, guard(ENDURE, true));
both_sides!(pain_split_during_substitute, guard(SUBSTITUTE, false));
both_sides!(pain_split_during_protect, guard(PROTECT, false));
both_sides!(pain_split_during_detect, guard(DETECT, false));
both_sides!(pain_split_during_fly, guard(FLY, false));
both_sides!(pain_split_during_dig, guard(DIG, false));

fn accuracy(side: Side, stage: i8, item: Item, roll: u8, hit: bool) -> Result<()> {
    let mut b = builder(
        side,
        mon(SNORLAX, [PAIN_SPLIT]).hp(20),
        mon(MEW, [SPLASH]).item(item),
    )
    .stage(side, Accuracy, stage)
    .start()?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        PAIN_SPLIT,
        SPLASH,
    )?;
    assert_eq!(t.after.active(side).hp, if hit { 97 } else { 20 });
    assert_eq!(
        t.accuracy_checks.len(),
        usize::from(crate::GEN == 2 && (stage < 0 || item != item::NO_ITEM))
    );
    Ok(())
}
both_sides!(unmodified_accuracy, accuracy(0, item::NO_ITEM, 255, true));
both_sides!(
    low_accuracy_hits_on_low_roll,
    accuracy(-6, item::NO_ITEM, 0, true)
);
both_sides!(
    low_accuracy_high_roll,
    accuracy(-6, item::NO_ITEM, 255, crate::GEN == 3)
);
both_sides!(
    powder_hits_on_low_roll,
    accuracy(0, item::BRIGHTPOWDER, 0, true)
);
both_sides!(
    powder_high_roll,
    accuracy(0, item::BRIGHTPOWDER, 255, crate::GEN == 3)
);
