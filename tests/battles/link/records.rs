//! Start with a saved link record and complete the battle on both consoles.
//! The overall counters and each opponent's counters are independent.
use super::*;

fn save(b: &mut Emulator, key: &str, value: LinkScore) -> Result<()> {
    b.put_word(&format!("{key}Wins"), value.wins)?;
    b.put_word(&format!("{key}Losses"), value.losses)?;
    b.put_word(&format!("{key}Draws"), value.draws)
}

fn seed(b: &mut Emulator, slot: u8, id: u16, name: [u8; 10], value: LinkScore) -> Result<()> {
    let key = format!("sLinkBattleRecord{slot}");
    b.put_word(&format!("{key}ID"), id)?;
    b.write(&format!("{key}Name"), &name)?;
    save(b, &key, value)
}

fn score(wins: u16, losses: u16, draws: u16) -> LinkScore {
    LinkScore {
        wins,
        losses,
        draws,
    }
}

fn consoles(side: Side) -> Result<(Emulator, Emulator)> {
    let mut local = console(side, mon(EEVEE, [SPLASH]))?;
    let mut remote = console(side.other(), mon(PIKACHU, [SPLASH]))?;
    for b in [&mut local, &mut remote] {
        b.write("sLinkBattleStats", &[0; 96])?;
    }
    Ok((local, remote))
}

fn finish(side: Side, a: Emulator, b: Emulator, outcome: Outcome) -> Result<LinkBattle> {
    let club = if side == Player {
        CableClub::with_records(a, b)?
    } else {
        CableClub::with_records(b, a)?
    };
    let mut battle = club.battle(Some(STREAM))?;
    let turn = match outcome {
        Outcome::Won => play(&mut battle, side, SPLASH, Run)?,
        Outcome::Lost => play(&mut battle, side, Run, SPLASH)?,
        Outcome::Draw => play(&mut battle, side, Run, Run)?,
        _ => unreachable!(),
    };
    synced(&turn);
    assert_eq!(turn.view(side).after.outcome, outcome);
    battle.finish()?;
    Ok(battle)
}

fn rematch(side: Side, result: Outcome, previous: LinkScore, updated: LinkScore) -> Result<()> {
    let (mut local, remote) = consoles(side)?;
    let id = remote.word("wPlayerID")?;
    let name = remote.read("wPlayerName")?;
    save(&mut local, "sLinkBattle", previous)?;
    seed(&mut local, 1, id, name, previous)?;
    let battle = finish(side, local, remote, result)?;
    assert_eq!(battle.score(side)?, updated);
    assert_eq!(battle.record(side)?, (id, updated));
    let b = battle.emulator(side);
    assert_eq!(b.read::<10>("sLinkBattleRecord1Name")?, name);
    assert_eq!(b.read::<18>("sLinkBattleRecord2")?, [0; 18]);
    Ok(())
}

both_sides!(
    wins_carry_to_the_high_byte,
    rematch(Outcome::Won, score(255, 45, 5), score(256, 45, 5))
);
both_sides!(
    losses_carry_to_the_high_byte,
    rematch(Outcome::Lost, score(20, 255, 15), score(20, 256, 15))
);
both_sides!(
    draws_carry_to_the_high_byte,
    rematch(Outcome::Draw, score(63, 41, 255), score(63, 41, 256))
);

// At 9,999 each counter stops independently. Carry from 9,998 must still
// work on the matching opponent even when the overall count is full.
fn limit(side: Side, result: Outcome, capped: bool, expected: LinkScore) -> Result<()> {
    let (mut local, remote) = consoles(side)?;
    let id = remote.word("wPlayerID")?;
    let name = remote.read("wPlayerName")?;
    let total = score(9999, 9999, 9999);
    let prior = if capped {
        total
    } else {
        score(9998, 9998, 9998)
    };
    save(&mut local, "sLinkBattle", total)?;
    seed(&mut local, 1, id, name, prior)?;
    let battle = finish(side, local, remote, result)?;
    assert_eq!(battle.score(side)?, total);
    assert_eq!(battle.record(side)?, (id, expected));
    Ok(())
}
both_sides!(
    opponent_wins_reach_the_limit,
    limit(Outcome::Won, false, score(9999, 9998, 9998))
);
both_sides!(
    opponent_losses_reach_the_limit,
    limit(Outcome::Lost, false, score(9998, 9999, 9998))
);
both_sides!(
    opponent_draws_reach_the_limit,
    limit(Outcome::Draw, false, score(9998, 9998, 9999))
);
both_sides!(
    wins_stop_at_the_limit,
    limit(Outcome::Won, true, score(9999, 9999, 9999))
);
both_sides!(
    losses_stop_at_the_limit,
    limit(Outcome::Lost, true, score(9999, 9999, 9999))
);
both_sides!(
    draws_stop_at_the_limit,
    limit(Outcome::Draw, true, score(9999, 9999, 9999))
);

fn row(b: &LinkBattle, side: Side, slot: u8) -> Result<(u16, [u8; 10], LinkScore)> {
    let emu = b.emulator(side);
    let key = format!("sLinkBattleRecord{slot}");
    Ok((
        emu.word(&format!("{key}ID"))?,
        emu.read(&format!("{key}Name"))?,
        score(
            emu.word(&format!("{key}Wins"))?,
            emu.word(&format!("{key}Losses"))?,
            emu.word(&format!("{key}Draws"))?,
        ),
    ))
}

// Same Trainer ID and same name are both required for a rematch.
fn identity(side: Side, change_id: bool, change_name: bool) -> Result<()> {
    let (mut local, remote) = consoles(side)?;
    let id = remote.word("wPlayerID")?;
    let name = remote.read::<10>("wPlayerName")?;
    let old_id = if change_id { 0x1234 } else { id };
    let mut old_name = name;
    if change_name {
        old_name[1] = 0x82;
    }
    let previous = score(7, 3, 1);
    save(&mut local, "sLinkBattle", previous)?;
    seed(&mut local, 1, old_id, old_name, previous)?;
    let b = finish(side, local, remote, Outcome::Won)?;
    let updated = score(8, 3, 1);
    assert_eq!(b.score(side)?, updated);
    if change_id || change_name {
        assert_eq!(row(&b, side, 1)?, (old_id, old_name, previous));
        assert_eq!(row(&b, side, 2)?, (id, name, results::WIN));
    } else {
        assert_eq!(row(&b, side, 1)?, (id, name, updated));
        assert_eq!(row(&b, side, 2)?, (0, [0; 10], LinkScore::default()));
    }
    Ok(())
}

both_sides!(a_repeat_opponent_uses_one_record, identity(false, false));
both_sides!(the_same_name_with_a_different_id, identity(true, false));
both_sides!(the_same_id_with_a_different_name, identity(false, true));
both_sides!(another_opponent_has_a_separate_record, identity(true, true));

// The table sorts by the number of meetings, including losses and draws.
// Opponents with the same number of battles keep their existing order.
fn ordering(side: Side, ahead: u16) -> Result<()> {
    let (mut local, remote) = consoles(side)?;
    let id = remote.word("wPlayerID")?;
    let name = remote.read::<10>("wPlayerName")?;
    let other = [0x80, 0x81, 0x82, 0x50, 0, 0, 0, 0, 0, 0];
    save(&mut local, "sLinkBattle", score(ahead, 7, 4))?;
    seed(&mut local, 1, 123, other, score(ahead, 0, 0))?;
    seed(&mut local, 2, id, name, score(0, 7, 4))?;
    let b = finish(side, local, remote, Outcome::Draw)?;
    assert_eq!(b.score(side)?, score(ahead, 7, 5));
    let (first, second) = if ahead < 12 { (2, 1) } else { (1, 2) };
    assert_eq!(row(&b, side, first)?, (123, other, score(ahead, 0, 0)));
    assert_eq!(row(&b, side, second)?, (id, name, score(0, 7, 5)));
    Ok(())
}
both_sides!(a_draw_can_move_an_opponent_to_first, ordering(11));
both_sides!(a_tie_in_meetings_keeps_the_order, ordering(12));
both_sides!(fewer_meetings_keep_the_second_slot, ordering(13));

fn full(side: Side) -> Result<()> {
    let (mut local, remote) = consoles(side)?;
    let id = remote.word("wPlayerID")?;
    let name = remote.read::<10>("wPlayerName")?;
    let opponent = |slot: u8| [0x8e, 0x80 + slot, 0x50, 0, 0, 0, 0, 0, 0, 0];
    save(&mut local, "sLinkBattle", score(25, 0, 0))?;
    for slot in 1..=5 {
        seed(
            &mut local,
            slot,
            slot.into(),
            opponent(slot),
            score(8 - u16::from(slot), 0, 0),
        )?;
    }
    let b = finish(side, local, remote, Outcome::Lost)?;
    assert_eq!(b.score(side)?, score(25, 1, 0));
    for slot in 1..=4 {
        assert_eq!(
            row(&b, side, slot)?,
            (
                slot.into(),
                opponent(slot),
                score(8 - u16::from(slot), 0, 0)
            )
        );
    }
    assert_eq!(row(&b, side, 5)?, (id, name, results::LOSS));
    Ok(())
}
both_sides!(a_new_opponent_replaces_only_the_fifth_record, full());
