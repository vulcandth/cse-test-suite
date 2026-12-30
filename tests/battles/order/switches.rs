use super::*;

fn change(side: Side, held: Item, action: Action, slot: u8) -> Result<()> {
    let mut b = battle(
        side,
        [mon(SNORLAX, [SPLASH]), mon(MEW, [SPLASH])],
        mon(JOLTEON, [QUICK_ATTACK]).item(held),
    )?;
    let t = play(&mut b, side, action, QUICK_ATTACK)?;
    assert_eq!(t.first == side, slot == 2);
    assert_eq!(t.hits[0].target_slot, slot);
    assert_eq!(t.after.active(side).slot, slot);
    Ok(())
}

both_sides!(
    a_switch_precedes_quick_attack,
    change(item::NO_ITEM, switch(2), 2)
);
both_sides!(
    an_ordinary_move_follows_quick_attack,
    change(item::NO_ITEM, SPLASH.into(), 1)
);
both_sides!(
    quick_claw_cannot_prevent_a_switch,
    change(item::QUICK_CLAW, switch(2), 2)
);
