use super::*;

fn caster() -> Mon {
    mon(MEW, [SPLASH, GROWTH, FUTURE_SIGHT, AMNESIA])
}
fn stats(side: Side, pre: Move, post: Move, defending: bool, loss: u16) -> Result<()> {
    let mut b = battle(side, caster(), caster())?;
    let act = |b: &mut Battle, v| {
        if defending {
            play(b, side, SPLASH, v)
        } else {
            play(b, side, v, SPLASH)
        }
    };
    act(&mut b, pre)?;
    let t = play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    assert!(t.hits.is_empty());
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.active(side).pp(FUTURE_SIGHT), 14);
    let t = act(&mut b, post)?;
    assert!(t.hits.is_empty());
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.movement, FUTURE_SIGHT);
    assert!(!hit.critical);
    assert_eq!(hit.damage(), loss);
    assert_eq!(t.after.active(side).pp(FUTURE_SIGHT), 14);
    Ok(())
}

// At level 50 unboosted Mew versus Mew gives 22 * 80 / 50 + 2.
// No STAB or Psychic effectiveness applies to this delayed attack.
both_sides!(unchanged_special_stats, stats(SPLASH, SPLASH, false, 37));
both_sides!(growth_before_the_forecast, stats(GROWTH, SPLASH, false, 54));
both_sides!(growth_after_the_forecast, stats(SPLASH, GROWTH, false, 37));
both_sides!(
    amnesia_before_the_forecast,
    stats(AMNESIA, SPLASH, true, 19)
);
both_sides!(amnesia_after_the_forecast, stats(SPLASH, AMNESIA, true, 37));

fn change(side: Side, user: bool, target: bool) -> Result<()> {
    let mut b = battle(
        side,
        [caster(), mon(MAGIKARP, [SPLASH])],
        [caster(), mon(UMBREON, [SPLASH])],
    )?;
    play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    let choice = |v| if v { switch(2) } else { SPLASH.into() };
    play(&mut b, side, choice(user), choice(target))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.before.active(side).slot, 1 + u8::from(user));
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.target_slot, 1 + u8::from(target));
    assert_eq!(hit.damage(), 37);
    assert_eq!(b.party(side, 1)?.pp(FUTURE_SIGHT), 14);
    Ok(())
}
both_sides!(neither_member_switches, change(false, false));
both_sides!(
    magikarp_cannot_replace_the_stored_attack,
    change(true, false)
);
both_sides!(
    umbreon_takes_the_damage_set_against_mew,
    change(false, true)
);
both_sides!(both_members_switch, change(true, true));

fn repeat(side: Side, turn: u8) -> Result<()> {
    let mut b = battle(side, caster(), caster())?;
    for n in 1..=6 {
        let action = if n == 1 || n == turn {
            FUTURE_SIGHT
        } else {
            SPLASH
        };
        let t = play(&mut b, side, action, SPLASH)?;
        let hit = n == 3 || turn == 4 && n == 6;
        assert_eq!(t.hits_by(side).count(), usize::from(hit), "turn {n}");
        assert_eq!(t.messages.contains("TargetWasHitByFutureSight"), hit);
        assert_eq!(
            t.after.active(side).pp(FUTURE_SIGHT),
            14 - u8::from(n >= turn)
        );
    }
    Ok(())
}
both_sides!(cannot_overwrite_on_turn_two, repeat(2));
both_sides!(cannot_overwrite_on_the_impact_turn, repeat(3));
both_sides!(a_new_forecast_on_turn_four, repeat(4));

fn response(side: Side, action: Move, early: bool, hit: bool) -> Result<()> {
    let mut b = battle(side, caster(), mon(MEW, [SPLASH, action]))?;
    let t = play(
        &mut b,
        side,
        FUTURE_SIGHT,
        if early { action } else { SPLASH },
    )?;
    assert_eq!(t.hits.len(), 0);
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, SPLASH, if early { SPLASH } else { action })?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    if hit {
        let h = t.hits_by(side).next().unwrap();
        assert_eq!(h.hit_substitute, action == SUBSTITUTE);
        assert_eq!(h.damage() + h.substitute_damage(), 37);
    }
    Ok(())
}
both_sides!(protect_on_the_forecast, response(PROTECT, true, true));
both_sides!(protect_on_impact, response(PROTECT, false, true));
both_sides!(substitute_on_the_forecast, response(SUBSTITUTE, true, true));
both_sides!(substitute_on_impact, response(SUBSTITUTE, false, true));
both_sides!(fly_on_impact, response(FLY, false, false));
both_sides!(dig_on_impact, response(DIG, false, false));
gen3_only! {
    both_sides!(
        dive_on_impact,
        response(DIVE, false, false),
        ignore_gen3 = "Future Sight hits during Dive. See docs/regressions.md."
    );
}

fn accuracy(side: Side, roll: u8, hit: bool) -> Result<()> {
    let mut b = battle(side, caster(), caster())?;
    play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(b.accuracy_roll(side, roll), side, SPLASH, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(last_hit_roll, accuracy(228, true));
both_sides!(first_miss_roll, accuracy(229, false));
