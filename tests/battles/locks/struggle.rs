use super::*;

fn struggle(side: Side, target: Species, damage: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [GROWL, SPLASH])
            .pp(SPLASH, 0)
            .pp(GROWL, 0)
            .pp_ups(GROWL, 3),
        mon(target, [SPLASH]),
    )?;
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(STRUGGLE)]);
    let t = play(&mut b, side, STRUGGLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert_eq!(hit.movement, STRUGGLE);
    assert!(hit.damage() > 0);
    if damage {
        let actor = t.after.active(side);
        assert_eq!(actor.max_hp - actor.hp, (hit.damage() / 4).max(1));
    } else {
        assert_eq!(t.after.active(side).pp_ups(GROWL), 3);
        assert_eq!(t.after.active(side).remaining_pp, [0; 4]);
    }
    Ok(())
}

both_sides!(no_pp_uses_struggle, struggle(EEVEE, false));
both_sides!(struggle_hits_a_ghost, struggle(GASTLY, false));
both_sides!(recoil_is_one_quarter_of_damage, struggle(EEVEE, true));

fn last_point(side: Side, n: u8, next: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(PRIMEAPE, [GROWL, TACKLE])
            .pp(GROWL, 0)
            .pp(TACKLE, n)
            .pp_ups(TACKLE, 3),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(next)]);
    let t = play(&mut b, side, next, SPLASH)?;
    assert_eq!(t.hits[0].movement, next);
    assert_eq!(t.after.active(side).pp_ups(TACKLE), 3);
    assert_eq!(t.after.active(side).pp(TACKLE), 0);
    Ok(())
}

both_sides!(last_pp_forces_struggle_next_turn, last_point(1, STRUGGLE));
both_sides!(
    one_remaining_pp_still_allows_the_move,
    last_point(2, TACKLE)
);
