//! Actions use one-based slots in the fixture and zero-based move
//! numbers in the low nibble of a battle byte.
use super::*;

fn slot(side: Side, movement: Move, index: u8) -> Result<()> {
    let mut b = ready()?;
    let reply = if index == 1 { DEFENSE_CURL } else { SPLASH };
    let t = play(&mut b, side, movement, reply)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.exchanges.len(), 1);
    assert_eq!(local.exchanges[0].sent, LinkAction::Move(index));
    assert_eq!(remote.exchanges[0].received, LinkAction::Move(index));
    assert_eq!(
        remote.after.opponent.pp(movement) + 1,
        local.before.player.pp(movement)
    );
    synced(&t);
    Ok(())
}
both_sides!(splash_uses_the_first_move_slot, slot(SPLASH, 1));
both_sides!(tackle_uses_the_second_move_slot, slot(TACKLE, 2));
both_sides!(defense_curl_uses_the_third_move_slot, slot(DEFENSE_CURL, 3));
both_sides!(
    quick_attack_uses_the_fourth_move_slot,
    slot(QUICK_ATTACK, 4)
);

fn packet(side: Side, movement: Move, code: u8) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let (player, other) = if side == Player {
        (code, 0x80)
    } else {
        (0x80, code)
    };
    assert!(t.bytes.contains(&LinkByte {
        player,
        opponent: Some(other)
    }));
    Ok(())
}
both_sides!(
    move_two_sends_the_battle_header_and_one,
    packet(TACKLE, 0x81)
);
both_sides!(
    move_four_sends_the_battle_header_and_three,
    packet(QUICK_ATTACK, 0x83)
);

fn mapping(side: Side, a: Move, b: Move, slot: u8) -> Result<()> {
    let mut link = start(
        side,
        mon(RAICHU, [TACKLE, SPLASH]),
        mon(SNORLAX, [SPLASH, TACKLE]),
    )?;
    let t = play(&mut link, side, a, b)?;
    let view = t.view(side);
    assert_eq!(
        view.exchanges,
        [LinkExchange {
            sent: LinkAction::Move(slot),
            received: LinkAction::Move(slot)
        }]
    );
    assert_eq!(view.hits.len(), 1);
    assert_eq!(
        view.hits[0].user,
        if a == TACKLE { Player } else { Opponent }
    );
    synced(&t);
    Ok(())
}
both_sides!(
    the_first_slot_can_mean_tackle_or_splash,
    mapping(TACKLE, SPLASH, 1)
);
both_sides!(
    the_second_slot_can_mean_splash_or_tackle,
    mapping(SPLASH, TACKLE, 2)
);

fn pp(side: Side, n: u8, movement: Move, expected: LinkAction) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE]).pp(TACKLE, n), wall())?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.view(side).exchanges[0].sent, expected);
    assert_eq!(t.view(side.other()).exchanges[0].received, expected);
    assert_eq!(t.view(side).hits[0].movement, movement);
    assert_eq!(t.view(side).after.player.pp(TACKLE), 0);
    synced(&t);
    Ok(())
}
both_sides!(
    zero_pp_sends_struggle,
    pp(0, STRUGGLE, LinkAction::Struggle)
);
both_sides!(
    one_pp_sends_the_selected_move,
    pp(1, TACKLE, LinkAction::Move(1))
);

fn choice(side: Side, action: impl Into<Action>, valid: bool) -> Result<()> {
    let b = ready()?;
    let before = b.emulator(side).elapsed_dots();
    assert_eq!(b.check_action(side, action).is_ok(), valid);
    assert_eq!(b.emulator(side).elapsed_dots(), before);
    Ok(())
}
both_sides!(a_local_move_is_available, choice(TACKLE, true));
both_sides!(a_reserve_can_enter, choice(switch(6), true));
both_sides!(a_seventh_slot_cannot_enter, choice(switch(7), false));
both_sides!(the_active_slot_cannot_enter_again, choice(switch(1), false));
both_sides!(an_unknown_move_is_invalid, choice(SURF, false));
both_sides!(a_human_player_can_forfeit, choice(Run, true));
both_sides!(a_human_player_cannot_use_auto, choice(Auto, false));
both_sides!(
    the_bag_is_unavailable,
    choice(use_item(item::POTION), false)
);
