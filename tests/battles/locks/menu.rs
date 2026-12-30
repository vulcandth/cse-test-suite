use super::*;

fn choices(side: Side, pp: u8, expected: &[Move]) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, GROWL, TACKLE]).pp(TACKLE, pp),
        mon(SNORLAX, [SPLASH]),
    )?;
    let menu = b.fight_menu(side)?;
    assert_eq!(
        menu.actions,
        expected
            .iter()
            .copied()
            .map(Action::Move)
            .collect::<Vec<_>>()
    );
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.before.active(side).pp(TACKLE), pp);
    Ok(())
}

both_sides!(
    one_pp_allows_both_status_and_attack,
    choices(1, &[SPLASH, GROWL, TACKLE])
);
both_sides!(
    status_moves_remain_at_zero_attack_pp,
    choices(0, &[SPLASH, GROWL])
);

fn rolls(side: Side, roll: u8, hits: usize) -> Result<()> {
    let mut b = battle(side, mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    b.accuracy_roll(side, roll);
    for _ in 0..2 {
        assert_eq!(b.fight_menu(side)?.actions, [Action::Move(TACKLE)]);
    }
    assert_eq!(play(&mut b, side, TACKLE, SPLASH)?.hits.len(), hits);
    Ok(())
}

both_sides!(the_menu_keeps_the_next_miss, rolls(255, 0));
both_sides!(the_menu_keeps_the_next_hit, rolls(0, 1));

#[test]
fn a_battle_result_has_no_fight_menu() -> Result<()> {
    let mut b = battle(
        Player,
        mon(MEW, [DRAGON_RAGE]),
        mon(SNORLAX, [SPLASH]).hp(40),
    )?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    for side in [Player, Opponent] {
        assert!(b.fight_menu(side).is_err());
    }
    Ok(())
}
