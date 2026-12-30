use super::*;

fn overlap(side: Side, first: Move, next: Move, expected: Action) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [WATER_GUN, TACKLE]), reserve()],
        mon(SNORLAX, [ENCORE, DISABLE, SPLASH]),
    )?;
    if first == ENCORE {
        b.roll_for(ENCORE_TIME, 2);
    }
    play(&mut b, side, TACKLE, first)?;
    if next == DISABLE {
        b.roll_for(DISABLE_TIME, 3);
    }
    play(&mut b, side, TACKLE, next)?;
    let user = b.state().active(side);
    assert_eq!(user.encored_move, (first == ENCORE).then_some(TACKLE));
    assert_eq!(user.disabled_move, (next == DISABLE).then_some(TACKLE));
    assert_eq!(b.fight_menu(side)?.actions, [expected]);
    b.check_action(side, switch(2))?;
    let t = play(&mut b, side, expected, SPLASH)?;
    let hit = match expected {
        Action::Move(m) => Some(m),
        _ => None,
    };
    assert_eq!(t.hits.first().map(|h| h.movement), hit);
    if hit.is_none() || hit == Some(STRUGGLE) {
        assert_eq!(
            t.after.active(side).remaining_pp,
            t.before.active(side).remaining_pp
        );
    }
    Ok(())
}

core_only! {
    both_sides!(
        disable_during_encore_prevents_the_action,
        overlap(ENCORE, DISABLE, Continue)
    );
}
gen3_only! {
    both_sides!(
        disable_during_encore_requires_struggle,
        overlap(ENCORE, DISABLE, STRUGGLE.into()),
        ignore_both =
            "The encored move stays disabled instead of using Struggle. See docs/regressions.md."
    );
}
both_sides!(
    encore_without_disable_requires_tackle,
    overlap(ENCORE, SPLASH, TACKLE.into())
);
both_sides!(
    disable_without_encore_allows_water_gun,
    overlap(SPLASH, DISABLE, WATER_GUN.into())
);

fn clears(side: Side, effect: Move, leave: bool) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH, TACKLE]), mon(EEVEE, [SPLASH, TACKLE])],
        mon(SNORLAX, [effect, SPLASH]),
    )?;
    let caller = if effect == ENCORE {
        ENCORE_TIME
    } else {
        DISABLE_TIME
    };
    play(b.roll_for(caller, 3), side, TACKLE, effect)?;
    if leave {
        play(&mut b, side, switch(2), SPLASH)?;
        let next = b.state().active(side);
        assert_eq!(next.slot, 2);
        assert_eq!(next.encored_move, None);
        assert_eq!(next.disabled_move, None);
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        let m = if effect == DISABLE { SPLASH } else { TACKLE };
        for _ in 0..2 {
            play(&mut b, side, m, SPLASH)?;
        }
    }
    let user = b.state().active(side);
    assert_eq!(user.slot, 1);
    assert_eq!(
        user.encored_move,
        (!leave && effect == ENCORE).then_some(TACKLE)
    );
    assert_eq!(
        user.disabled_move,
        (!leave && effect == DISABLE).then_some(TACKLE)
    );
    if leave {
        b.check_action(side, TACKLE)?;
        b.check_action(side, SPLASH)?;
    }
    Ok(())
}

both_sides!(switching_out_clears_encore, clears(ENCORE, true));
both_sides!(staying_in_keeps_encore, clears(ENCORE, false));
both_sides!(switching_out_clears_disable, clears(DISABLE, true));
both_sides!(staying_in_keeps_disable, clears(DISABLE, false));
