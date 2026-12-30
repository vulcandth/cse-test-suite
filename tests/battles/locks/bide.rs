use super::*;

const LENGTH: &str = "BattleCommand_UnleashEnergy.got_damage";

fn begin(side: Side, target: Species, roll: u8, first: Move) -> Result<(Battle, u16)> {
    let user = mon(MEW, [BIDE, SPLASH]);
    let mut b = battle(
        side,
        [user, reserve()],
        mon(target, [TACKLE, WATER_GUN, SPLASH, PROTECT]).level(40),
    )?;
    let t = play(b.optional_roll_for(LENGTH, roll), side, BIDE, first)?;
    assert_eq!(t.first, side);
    assert!(t.after.active(side).biding());
    assert_eq!(t.after.active(side).pp(BIDE), 9);
    assert_eq!(b.fight_menu(side)?.actions, [Continue]);
    assert!(b.check_action(side, SPLASH).is_err());
    let loss = t.before.active(side).hp - t.after.active(side).hp;
    assert_eq!(loss > 0, first != SPLASH);
    Ok((b, loss))
}
fn duration(side: Side, roll: u8, turns: u8) -> Result<()> {
    let (mut b, _) = begin(side, SNORLAX, roll, SPLASH)?;
    for n in (1..=turns).rev() {
        let user = b.state().active(side);
        assert_eq!(user.bide_turns(), n);
        let t = play(&mut b, side, Continue, SPLASH)?;
        assert!(t.hits.is_empty());
        assert_eq!(t.after.active(side).pp(BIDE), 9);
        assert_eq!(t.after.active(side).biding(), n > 1);
        if n == 1 {
            t.messages.assert_contains("UnleashedEnergy");
        }
    }
    free(&b, side)
}

both_sides!(short_wait_spends_one_pp, duration(0, 2));
both_sides!(
    long_wait_spends_one_pp,
    duration(1, if crate::GEN == 2 { 3 } else { 2 }),
    ignore_gen3 = "Bide sometimes waits three turns in Gen3. See docs/regressions.md."
);

fn release(
    side: Side,
    target: Species,
    first: Move,
    next: Move,
    defense: Move,
    returns: bool,
) -> Result<()> {
    let (mut b, start) = begin(side, target, 0, first)?;
    let second = play(&mut b, side, Continue, next)?;
    let total = start + second.before.active(side).hp - second.after.active(side).hp;
    assert_eq!(total > 0, first != SPLASH || next != SPLASH);
    let t = play(&mut b, side, Continue, defense)?;
    assert!(!t.after.active(side).biding());
    assert_eq!(t.after.active(side).pp(BIDE), 9);
    let damage = t.before.active(side.other()).hp - t.after.active(side.other()).hp;
    assert_eq!(damage, if returns { 2 * total } else { 0 });
    assert_eq!(t.hits_by(side).count(), usize::from(returns));
    if returns {
        assert_eq!(t.hits[0].movement, BIDE);
    }
    Ok(())
}

both_sides!(
    no_damage_returns_nothing,
    release(SNORLAX, SPLASH, SPLASH, SPLASH, false)
);
both_sides!(
    only_the_initial_hit,
    release(SNORLAX, TACKLE, SPLASH, SPLASH, true)
);
both_sides!(
    only_the_second_hit,
    release(SNORLAX, SPLASH, TACKLE, SPLASH, true)
);
both_sides!(
    stores_special_damage,
    release(SNORLAX, WATER_GUN, SPLASH, SPLASH, true)
);
both_sides!(
    adds_physical_and_special_hits,
    release(SNORLAX, TACKLE, WATER_GUN, SPLASH, true)
);
both_sides!(
    adds_two_physical_hits,
    release(SNORLAX, TACKLE, TACKLE, SPLASH, true)
);
both_sides!(
    protect_stops_the_release,
    release(SNORLAX, TACKLE, TACKLE, PROTECT, false)
);
both_sides!(
    ghost_ignores_the_release,
    release(GASTLY, TACKLE, SPLASH, SPLASH, false)
);
both_sides!(
    rock_does_not_resist_the_release,
    release(GEODUDE, TACKLE, SPLASH, SPLASH, true)
);

core_only! {
    #[test]
    fn switching_before_release_loses_the_stored_damage() -> Result<()> {
        let (mut b, _) = begin(Player, SNORLAX, 0, TACKLE)?;
        b.turn(switch(2), SPLASH)?;
        assert!(!b.player().biding());
        b.turn(switch(1), SPLASH)?;
        assert!(!b.player().biding());
        assert_eq!(b.player().pp(BIDE), 9);
        assert!(b.turn(SPLASH, SPLASH)?.hits.is_empty());
        Ok(())
    }

    #[test]
    fn run_is_available_while_storing() -> Result<()> {
        let mut b = Battle::wild(mon(MEW, [BIDE]), mon(SNORLAX, [SPLASH]))?;
        b.turn(BIDE, SPLASH)?;
        assert!(b.player().biding());
        assert_eq!(b.turn(Run, SPLASH)?.after.outcome, Outcome::Escaped);
        Ok(())
    }
}

fn priority(side: Side, first: Move, last: Move, returned: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [BIDE]), mon(SNORLAX, [SPLASH, QUICK_ATTACK]))?;
    let start = play(b.optional_roll_for(LENGTH, 0), side, BIDE, first)?;
    assert_eq!(
        start.first,
        if first == QUICK_ATTACK {
            side.other()
        } else {
            side
        }
    );
    play(&mut b, side, Continue, SPLASH)?;
    let t = play(&mut b, side, Continue, last)?;
    assert_eq!(
        t.first,
        if last == QUICK_ATTACK {
            side.other()
        } else {
            side
        }
    );
    let incoming = t.hits_by(side.other()).map(|h| h.damage()).sum::<u16>();
    assert_eq!(incoming > 0, last == QUICK_ATTACK);
    let outgoing = t.hits_by(side).map(|h| h.damage()).sum::<u16>();
    assert_eq!(outgoing, if returned { 2 * incoming } else { 0 });
    Ok(())
}

both_sides!(
    damage_before_storage_does_not_count,
    priority(QUICK_ATTACK, SPLASH, false)
);
both_sides!(
    damage_before_release_counts,
    priority(SPLASH, QUICK_ATTACK, true)
);
both_sides!(
    only_the_hit_while_storing_counts,
    priority(QUICK_ATTACK, QUICK_ATTACK, true)
);

fn substitute(side: Side, setup: Move, returns: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [BIDE, SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [SPLASH, TACKLE]).level(15),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(b.optional_roll_for(LENGTH, 0), side, BIDE, TACKLE)?;
    let hit = t.hits[0];
    assert_eq!(hit.hit_substitute, setup == SUBSTITUTE);
    assert_eq!(hit.damage() > 0, returns);
    play(&mut b, side, Continue, SPLASH)?;
    let t = play(&mut b, side, Continue, SPLASH)?;
    assert_eq!(
        t.hits_by(side).map(|h| h.damage()).sum::<u16>(),
        2 * hit.damage()
    );
    Ok(())
}
both_sides!(
    damage_to_a_substitute_does_not_count,
    substitute(SUBSTITUTE, false)
);
both_sides!(damage_without_a_substitute_counts, substitute(SPLASH, true));
