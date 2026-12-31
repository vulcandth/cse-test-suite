//! Observe the newly loaded record before any attack or faint check.
use super::entry::stats;
use super::*;

fn change(side: Side, slot: u8, forced: bool, attack: Move) -> Result<()> {
    let mut members = vec![mon(RAICHU, [SPLASH]).hp(if forced { 1 } else { 100 })];
    let (status, raw) = match slot {
        4 => (Status::Burn, 16),
        5 => (Status::Paralysis, 64),
        _ => (Status::Healthy, 0),
    };
    for n in 2..=6 {
        members.push(
            mon(EEVEE, MOVES)
                .hp(70 + u16::from(n))
                .caught_location(n)
                .status(status),
        );
    }
    let mut b = start(side, members, mon(SNORLAX, MOVES))?;
    let sender = if forced {
        b.replace(side, slot)?;
        Action::Move(SPLASH)
    } else {
        switch(slot)
    };
    let expected = b.party(side, Player, slot)?;
    let actions = if side == Player {
        [sender, attack.into()]
    } else {
        [attack.into(), sender]
    };
    let mut count = 0;
    let turn = b.turn_with_entry(actions[0], actions[1], |console, incoming, emu| {
        assert_eq!(console, side.other());
        assert_eq!(incoming, slot);
        assert_eq!(emu.species_at("wEnemyMonSpecies")?, EEVEE);
        assert_eq!(
            stats(emu, "wEnemyMon")?,
            (expected.level, raw, expected.hp, expected.max_hp)
        );
        count += 1;
        Ok(())
    })?;
    assert_eq!(count, 1);
    let local = turn.view(side);
    let remote = turn.view(side.other());
    let exchange = usize::from(forced);
    assert_eq!(local.exchanges.len(), exchange + 1);
    assert_eq!(local.exchanges[exchange].sent, LinkAction::Switch(slot));
    assert_eq!(
        remote.exchanges[exchange].received,
        LinkAction::Switch(slot)
    );
    assert_eq!(local.after.player.slot, slot);
    assert_eq!(remote.after.opponent.slot, slot);
    assert_eq!(remote.after.player.species, SNORLAX);
    assert_eq!(local.after.player.status, status);
    let attack_divisor = if status == Status::Burn { 2 } else { 1 };
    let speed_divisor = if status == Status::Paralysis { 4 } else { 1 };
    assert_eq!(local.after.player.attack, expected.attack / attack_divisor);
    assert_eq!(local.after.player.speed, expected.speed / speed_divisor);
    if forced {
        assert_eq!(b.party(side, Player, 1)?.hp, 0);
        assert_eq!(local.after.player.hp, expected.hp);
    } else if attack == TACKLE {
        assert_eq!(local.hits[0].target_slot, slot);
        assert!(local.after.player.hp < expected.hp);
        assert_eq!(b.party(side, Player, 1)?.hp, 100);
    } else {
        assert_eq!(local.after.player, remote.after.opponent);
    }
    synced(&turn);
    Ok(())
}

both_sides!(
    switch_to_slot_2_reaches_the_other_console,
    change(2, false, SPLASH),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    switch_to_slot_3_reaches_the_other_console,
    change(3, false, SPLASH),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    switch_to_slot_4_reaches_the_other_console,
    change(4, false, SPLASH),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    switch_to_slot_5_reaches_the_other_console,
    change(5, false, SPLASH),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    switch_to_slot_6_reaches_the_other_console,
    change(6, false, SPLASH),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    tackle_hits_the_new_member,
    change(2, false, TACKLE),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    a_faint_sends_the_selected_third_slot,
    change(3, true, TACKLE),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);
both_sides!(
    a_faint_can_send_the_last_slot,
    change(6, true, TACKLE),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);

fn stay(side: Side, hp: u16) -> Result<()> {
    let party = [mon(RAICHU, [SPLASH]).hp(hp), mon(EEVEE, MOVES)];
    let mut b = start(side, party, mon(SNORLAX, MOVES))?;
    let t = play(&mut b, side, SPLASH, TACKLE)?;
    let v = t.view(side);
    assert_eq!(v.exchanges.len(), 1);
    assert_eq!(v.hits[0].target_slot, 1);
    assert!(v.after.player.hp > 0 && v.after.player.hp < hp);
    assert_eq!(v.after.player.species, RAICHU);
    assert_eq!(v.after.player.slot, 1);
    assert_eq!(b.party(side, Player, 2)?.hp, 130);
    synced(&t);
    Ok(())
}

both_sides!(tackle_hits_the_lead_without_a_switch, stay(100));
both_sides!(a_surviving_lead_needs_no_second_exchange, stay(50));

gen3_regression! {
"InitEnemyMon copies level and HP one byte early. See docs/regressions.md.",
#[test]
fn two_switches_can_select_different_slots() -> Result<()> {
    let reserve = mon(EEVEE, MOVES).hp(80).caught_location(8);
    let mut b = pair(
        [mon(RAICHU, MOVES), reserve.clone()],
        [mon(SNORLAX, MOVES), mon(PIKACHU, MOVES), reserve],
    )?.battle(Some(STREAM))?;
    let mut count = 0;
    let turn = b.turn_with_entry(switch(2), switch(3), |console, slot, emu| {
        assert_eq!(slot, if console == Player { 3 } else { 2 });
        assert_eq!(stats(emu, "wEnemyMon")?, (50, 0, 80, 130));
        count += 1;
        Ok(())
    })?;
    assert_eq!(count, 2);
    assert_eq!(turn.view(Player).after.player.slot, 2);
    assert_eq!(turn.view(Opponent).after.player.slot, 3);
    synced(&turn);
    Ok(())
}
}
