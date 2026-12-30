use super::*;

fn slot(side: Side, index: usize, reply: Move) -> Result<()> {
    let mut moves = [TACKLE, SPLASH, GROWL, WATER_GUN];
    moves.swap(index, 0);
    let mut b = battle(
        side,
        mon(MEW, moves),
        mon(SNORLAX, [SPLASH, ENCORE, DISABLE]),
    )?;
    let t = play(&mut b, side, TACKLE, reply)?;
    let user = t.after.active(side);
    let menu = b.fight_menu(side)?;
    for (slot, m) in moves.into_iter().enumerate() {
        assert_eq!(
            user.remaining_pp[slot],
            t.before.active(side).remaining_pp[slot] - u8::from(slot == index)
        );
        let enabled = match reply {
            DISABLE => slot != index,
            ENCORE => slot == index,
            _ => true,
        };
        assert_eq!(menu.actions.contains(&Action::Move(m)), enabled);
        assert_eq!(b.check_action(side, m).is_ok(), enabled);
    }
    let selected = if reply == DISABLE { WATER_GUN } else { TACKLE };
    let t = play(&mut b, side, selected, SPLASH)?;
    assert_eq!(t.hits[0].movement, selected);
    assert_eq!(
        b.party(side, 1)?.pp(selected),
        t.before.active(side).pp(selected) - 1
    );
    Ok(())
}

both_sides!(encore_with_tackle_in_slot_1, slot(0, ENCORE));
both_sides!(disable_with_tackle_in_slot_1, slot(0, DISABLE));
both_sides!(splash_with_tackle_in_slot_1, slot(0, SPLASH));
both_sides!(encore_with_tackle_in_slot_2, slot(1, ENCORE));
both_sides!(disable_with_tackle_in_slot_2, slot(1, DISABLE));
both_sides!(splash_with_tackle_in_slot_2, slot(1, SPLASH));
both_sides!(encore_with_tackle_in_slot_3, slot(2, ENCORE));
both_sides!(disable_with_tackle_in_slot_3, slot(2, DISABLE));
both_sides!(splash_with_tackle_in_slot_3, slot(2, SPLASH));
both_sides!(encore_with_tackle_in_slot_4, slot(3, ENCORE));
both_sides!(disable_with_tackle_in_slot_4, slot(3, DISABLE));
both_sides!(splash_with_tackle_in_slot_4, slot(3, SPLASH));

fn exhausted(side: Side, reply: Move, ups: u8, pp: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, TACKLE])
            .pp_ups(TACKLE, ups)
            .pp(TACKLE, pp),
        mon(SNORLAX, [DISABLE, ENCORE]),
    )?;
    let t = play(&mut b, side, TACKLE, reply)?;
    let user = t.after.active(side);
    assert_eq!(user.pp(TACKLE), pp - 1);
    assert_eq!(user.pp_ups(TACKLE), ups);
    assert_eq!(
        user.disabled_move.or(user.encored_move),
        (pp > 1).then_some(TACKLE)
    );
    Ok(())
}

both_sides!(encore_at_0_pp_with_0_upgrades, exhausted(ENCORE, 0, 1));
both_sides!(encore_at_1_pp_with_0_upgrades, exhausted(ENCORE, 0, 2));
both_sides!(encore_at_0_pp_with_1_upgrades, exhausted(ENCORE, 1, 1));
both_sides!(encore_at_1_pp_with_1_upgrades, exhausted(ENCORE, 1, 2));
both_sides!(encore_at_0_pp_with_2_upgrades, exhausted(ENCORE, 2, 1));
both_sides!(encore_at_1_pp_with_2_upgrades, exhausted(ENCORE, 2, 2));
both_sides!(encore_at_0_pp_with_3_upgrades, exhausted(ENCORE, 3, 1));
both_sides!(encore_at_1_pp_with_3_upgrades, exhausted(ENCORE, 3, 2));
both_sides!(disable_at_0_pp_with_0_upgrades, exhausted(DISABLE, 0, 1));
both_sides!(disable_at_1_pp_with_0_upgrades, exhausted(DISABLE, 0, 2));
both_sides!(
    disable_at_0_pp_with_1_upgrades,
    exhausted(DISABLE, 1, 1),
    ignore_both = "Disable counts PP Up bits as remaining PP. See docs/regressions.md."
);
both_sides!(disable_at_1_pp_with_1_upgrades, exhausted(DISABLE, 1, 2));
both_sides!(
    disable_at_0_pp_with_2_upgrades,
    exhausted(DISABLE, 2, 1),
    ignore_both = "Disable counts PP Up bits as remaining PP. See docs/regressions.md."
);
both_sides!(disable_at_1_pp_with_2_upgrades, exhausted(DISABLE, 2, 2));
both_sides!(
    disable_at_0_pp_with_3_upgrades,
    exhausted(DISABLE, 3, 1),
    ignore_both = "Disable counts PP Up bits as remaining PP. See docs/regressions.md."
);
both_sides!(disable_at_1_pp_with_3_upgrades, exhausted(DISABLE, 3, 2));

fn no_history(side: Side, condition: Move, first: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [TACKLE, SPLASH]),
        mon(MEW, [condition, SPLASH]),
    )?;
    if first != SPLASH {
        play(&mut b, side, first, SPLASH)?;
    }
    let t = play(&mut b, side, SPLASH, condition)?;
    let user = t.after.active(side);
    assert_eq!(
        user.disabled_move.or(user.encored_move),
        (first != SPLASH).then_some(TACKLE)
    );
    Ok(())
}
both_sides!(disable_needs_a_previous_move, no_history(DISABLE, SPLASH));
both_sides!(disable_after_tackle, no_history(DISABLE, TACKLE));
both_sides!(encore_needs_a_previous_move, no_history(ENCORE, SPLASH));
both_sides!(encore_after_tackle, no_history(ENCORE, TACKLE));
