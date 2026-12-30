use super::*;

fn hit(side: Side, movement: Move, roll: u8, blocked: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SLOWBRO, [SWORDS_DANCE]),
        mon(MEW, [movement, SPLASH]).level(36),
    )?;
    let t = play(
        b.optional_roll_for(EFFECT, roll),
        side,
        SWORDS_DANCE,
        movement,
    )?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].damage() > 0);
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), if blocked { 0 } else { 2 });
    assert_eq!(
        user.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - u8::from(!blocked)
    );
    assert_eq!(t.messages.contains("Flinched"), blocked);
    let next = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(
        next.after.active(side).stage(Attack),
        user.stage(Attack) + 2
    );
    Ok(())
}

both_sides!(headbutt_below_the_limit, hit(HEADBUTT, 75, true));
both_sides!(headbutt_above_the_limit, hit(HEADBUTT, 78, false));

both_sides!(stomp_below_the_limit, hit(STOMP, 75, true));
both_sides!(stomp_above_the_limit, hit(STOMP, 78, false));

both_sides!(bite_below_the_limit, hit(BITE, 75, true));
both_sides!(bite_above_the_limit, hit(BITE, 78, false));

both_sides!(rolling_kick_below_the_limit, hit(ROLLING_KICK, 75, true));
both_sides!(rolling_kick_above_the_limit, hit(ROLLING_KICK, 78, false));

both_sides!(hyper_fang_below_the_limit, hit(HYPER_FANG, 24, true));
both_sides!(hyper_fang_above_the_limit, hit(HYPER_FANG, 27, false));

both_sides!(bone_club_below_the_limit, hit(BONE_CLUB, 24, true));
both_sides!(bone_club_above_the_limit, hit(BONE_CLUB, 27, false));

both_sides!(rock_slide_below_the_limit, hit(ROCK_SLIDE, 75, true));
both_sides!(rock_slide_above_the_limit, hit(ROCK_SLIDE, 78, false));

both_sides!(twister_below_the_limit, hit(TWISTER, 49, true));
both_sides!(twister_above_the_limit, hit(TWISTER, 53, false));

gen3_only! {
    both_sides!(needle_arm_below_the_limit, hit(NEEDLE_ARM, 75, true));
    both_sides!(needle_arm_above_the_limit, hit(NEEDLE_ARM, 78, false));
    both_sides!(astonish_below_the_limit, hit(ASTONISH, 75, true));
    both_sides!(astonish_above_the_limit, hit(ASTONISH, 78, false));
    both_sides!(extrasensory_below_the_limit, hit(EXTRASENSORY, 24, true));
    both_sides!(extrasensory_above_the_limit, hit(EXTRASENSORY, 27, false));
}

both_sides!(
    low_kick_loses_its_flinch_on_gen3,
    hit(LOW_KICK, 0, crate::GEN == 2)
);
both_sides!(
    low_kick_allows_action_on_a_high_roll,
    hit(LOW_KICK, 255, false)
);
both_sides!(ordinary_attack_allows_action, hit(TACKLE, 0, false));
gen3_only! {
    both_sides!(
        fake_out_flinches_on_entry,
        hit(FAKE_OUT, 0, true),
        ignore_both = "Fake Out uses a plain damaging effect. See docs/regressions.md."
    );
    both_sides!(
        fake_out_flinches_on_a_high_roll,
        hit(FAKE_OUT, 255, true),
        ignore_both = "Fake Out uses a plain damaging effect. See docs/regressions.md."
    );
}
