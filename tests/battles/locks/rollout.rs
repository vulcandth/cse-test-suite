use super::*;

// Equal base stats on both sides let the same fixture exercise a
// physical Rock move and a special Ice move at maximum damage.
fn ready(side: Side, attack: Move) -> Result<Battle> {
    let lead = mon(MEW, [SPLASH, attack, DEFENSE_CURL, BATON_PASS]).level(25);
    battle(
        side,
        [lead.clone(), lead],
        mon(MEW, [SPLASH, PROTECT]).level(80),
    )
}

fn hit(b: &mut Battle, side: Side, action: impl Into<Action>, attack: Move) -> Result<u16> {
    let t = play(b.accuracy_roll(side, 0), side, action, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, attack);
    assert!(!t.after.active(side.other()).fainted());
    Ok(t.hits[0].damage())
}
fn chain(side: Side, attack: Move, count: u8) -> Result<()> {
    let mut b = ready(side, attack)?;
    let pp = b.state().active(side).pp(attack);
    let first = hit(&mut b, side, attack, attack)?;
    for n in 2..=count {
        let user = b.state().active(side);
        assert_eq!(user.rollout_hits(), n - 1);
        check_lock(&b, side)?;
        hit(&mut b, side, Continue, attack)?;
    }
    let user = b.state().active(side);
    assert_eq!(user.pp(attack), pp - 1);
    if count == 5 {
        free(&b, side)?;
        assert_eq!(user.rollout_hits(), 0);
        assert_eq!(hit(&mut b, side, attack, attack)?, first);
        assert_eq!(b.state().active(side).pp(attack), pp - 2);
    } else {
        assert_eq!(user.rollout_hits(), count);
        check_lock(&b, side)?;
    }
    Ok(())
}

fn damage(side: Side, attack: Move, count: u8) -> Result<()> {
    let mut b = ready(side, attack)?;
    let a = u32::from(b.state().active(side).attack);
    let d = u32::from(b.state().active(side.other()).defense);
    let mut actual = hit(&mut b, side, attack, attack)?;
    for _ in 1..count {
        actual = hit(&mut b, side, Continue, attack)?;
    }
    let multiplier = 1 << (count - 1);
    let ordinary = |power: u32| 12 * power * a / d / 50 + 2;
    // Core scales the result. Gen3 doubles the power before division.
    let expected = if crate::GEN == 2 {
        ordinary(30) * multiplier
    } else {
        ordinary(30 * multiplier)
    };
    assert_eq!(u32::from(actual), expected);
    Ok(())
}

fn reset(side: Side, attack: Move, reply: Move) -> Result<()> {
    let mut b = ready(side, attack)?;
    let first = hit(&mut b, side, attack, attack)?;
    if reply == SPLASH {
        b.accuracy_roll(side, 255);
    }
    let t = play(&mut b, side, Continue, reply)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).rollout_hits(), 0);
    free(&b, side)?;
    assert_eq!(hit(&mut b, side, attack, attack)?, first);
    Ok(())
}
fn curl(side: Side, attack: Move, next: Action, boost: bool) -> Result<()> {
    let mut b = ready(side, attack)?;
    play(&mut b, side, DEFENSE_CURL, SPLASH)?;
    assert!(b.state().active(side).curled());
    let t = play(&mut b, side, next, SPLASH)?;
    let user = t.after.active(side);
    if next == Action::Move(BATON_PASS) {
        assert_eq!(user.slot, 2);
        assert_eq!(user.stage(Defense), 1);
    }
    assert_eq!(user.curled(), boost);
    let actual = hit(&mut b, side, attack, attack)?;
    let a = u32::from(user.attack);
    let d = u32::from(t.after.active(side.other()).defense);
    let loss = |power: u32| 12 * power * a / d / 50 + 2;
    let expected = if !boost {
        loss(30)
    } else if crate::GEN == 2 {
        loss(30) * 2
    } else {
        loss(60)
    };
    assert_eq!(u32::from(actual), expected);
    Ok(())
}

both_sides!(rollout_hit_1_damage, damage(ROLLOUT, 1));
both_sides!(
    rollout_hit_2_damage,
    damage(ROLLOUT, 2),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(
    rollout_hit_3_damage,
    damage(ROLLOUT, 3),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(
    rollout_hit_4_damage,
    damage(ROLLOUT, 4),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(
    rollout_hit_5_damage,
    damage(ROLLOUT, 5),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(rollout_lock_after_hit_4, chain(ROLLOUT, 4));
both_sides!(rollout_lock_after_hit_5, chain(ROLLOUT, 5));
both_sides!(rollout_resets_on_protect, reset(ROLLOUT, PROTECT));
both_sides!(rollout_resets_on_miss, reset(ROLLOUT, SPLASH));
both_sides!(
    rollout_after_two_curls,
    curl(ROLLOUT, DEFENSE_CURL.into(), true),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(
    rollout_after_curl_and_splash,
    curl(ROLLOUT, SPLASH.into(), true),
    ignore_gen3 = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
);
both_sides!(
    rollout_after_curl_and_switch,
    curl(ROLLOUT, switch(2), false)
);
both_sides!(
    rollout_after_curl_and_baton_pass,
    curl(ROLLOUT, BATON_PASS.into(), crate::GEN == 2),
    ignore_gen3 = "Baton Pass retains the Defense Curl flag. See docs/regressions.md."
);

gen3_only! {
    both_sides!(ice_ball_hit_1_damage, damage(ICE_BALL, 1));
    both_sides!(
        ice_ball_hit_2_damage,
        damage(ICE_BALL, 2),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(
        ice_ball_hit_3_damage,
        damage(ICE_BALL, 3),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(
        ice_ball_hit_4_damage,
        damage(ICE_BALL, 4),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(
        ice_ball_hit_5_damage,
        damage(ICE_BALL, 5),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(ice_ball_lock_after_hit_4, chain(ICE_BALL, 4));
    both_sides!(ice_ball_lock_after_hit_5, chain(ICE_BALL, 5));
    both_sides!(ice_ball_resets_on_protect, reset(ICE_BALL, PROTECT));
    both_sides!(ice_ball_resets_on_miss, reset(ICE_BALL, SPLASH));
    both_sides!(
        ice_ball_after_two_curls,
        curl(ICE_BALL, DEFENSE_CURL.into(), true),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(
        ice_ball_after_curl_and_splash,
        curl(ICE_BALL, SPLASH.into(), true),
        ignore_both = "Gen3 doubles damage after the base calculation. See docs/regressions.md."
    );
    both_sides!(
        ice_ball_after_curl_and_switch,
        curl(ICE_BALL, switch(2), false)
    );
    both_sides!(
        ice_ball_after_curl_and_baton_pass,
        curl(ICE_BALL, BATON_PASS.into(), crate::GEN == 2),
        ignore_both = "Baton Pass retains the Defense Curl flag. See docs/regressions.md."
    );
}
