use super::*;

fn forget(side_move: Move, decline: bool) -> Result<()> {
    let mut b = trainer(
        mon(SQUIRTLE, [QUICK_ATTACK, side_move, TACKLE, SPLASH])
            .level(6)
            .xp_to_next(1)
            .pp(TACKLE, 3)
            .pp_ups(TACKLE, 3),
    )?;
    b.replace_move(side_move, BUBBLE);
    if side_move == SURF {
        if decline {
            b.decline_move(BUBBLE);
        } else {
            b.replace_move(TACKLE, BUBBLE);
        }
    }
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        t.messages.contains("MoveCantForgetHMText"),
        side_move == SURF
    );
    let a = t.after.player;
    assert_eq!(a.moves[1], if side_move == SURF { SURF } else { BUBBLE });
    assert_eq!(
        a.moves[2],
        if side_move == SURF && !decline {
            BUBBLE
        } else {
            TACKLE
        }
    );
    if !decline {
        assert_eq!(a.pp(BUBBLE), 30);
        assert_eq!(a.pp_ups(BUBBLE), 0);
    }
    if a.moves[2] == TACKLE {
        assert_eq!(a.pp(TACKLE), 3);
        assert_eq!(a.pp_ups(TACKLE), 3);
    }
    assert_eq!(a.moves, b.party(Player, 1)?.moves);
    Ok(())
}
fn replace(slot: usize) -> Result<()> {
    let mut moves = [QUICK_ATTACK, LEER, TACKLE, SPLASH];
    let old = moves[slot];
    let mut b = trainer(
        mon(SQUIRTLE, moves)
            .level(6)
            .xp_to_next(1)
            .pp(old, 2)
            .pp_ups(old, 3),
    )?;
    let t = b.replace_move(old, BUBBLE).turn(QUICK_ATTACK, SPLASH)?;
    moves[slot] = BUBBLE;
    assert_eq!(t.learned_moves, [(1, BUBBLE)]);
    assert_eq!(t.after.player.moves, moves);
    let record = b.party(Player, 1)?;
    assert_eq!(record.moves, moves);
    assert_eq!(record.pp(BUBBLE), 30);
    assert_eq!(record.pp_ups(BUBBLE), 0);
    assert!(b.check_action(Player, old).is_err());
    b.check_action(Player, BUBBLE)?;
    Ok(())
}
fn offered(which: Move) -> Result<()> {
    let mut b = trainer(
        mon(SQUIRTLE, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
            .level(6)
            .xp_to_next(1),
    )?;
    let result = b.replace_move(TACKLE, which).turn(QUICK_ATTACK, SPLASH);
    if which == BUBBLE {
        result?;
    } else {
        let msg = format!("{:#}", result.unwrap_err());
        assert!(msg.contains("offered BUBBLE"), "{msg}");
    }
    Ok(())
}
#[test]
fn replace_slot_1() -> Result<()> {
    replace(0)
}

#[test]
fn replace_slot_2() -> Result<()> {
    replace(1)
}

#[test]
fn replace_slot_3() -> Result<()> {
    replace(2)
}

#[test]
fn replace_slot_4() -> Result<()> {
    replace(3)
}

#[test]
fn an_hm_cannot_be_replaced() -> Result<()> {
    forget(SURF, false)
}

#[test]
fn cancel_after_selecting_an_hm() -> Result<()> {
    forget(SURF, true)
}

#[test]
fn replace_a_regular_move_in_the_same_slot() -> Result<()> {
    forget(LEER, false)
}

#[test]
fn accept_the_expected_offer() -> Result<()> {
    offered(BUBBLE)
}

#[test]
fn refuse_a_mismatched_script() -> Result<()> {
    offered(WATER_GUN)
}

#[test]
fn a_full_moveset_requires_a_choice() -> Result<()> {
    let mut b = trainer(
        mon(SQUIRTLE, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
            .level(6)
            .xp_to_next(1),
    )?;
    let msg = format!("{:#}", b.turn(QUICK_ATTACK, SPLASH).unwrap_err());
    assert!(msg.contains("no choice for learning BUBBLE"), "{msg}");
    Ok(())
}
#[test]
fn a_missing_old_move_is_an_error() -> Result<()> {
    let mut b = trainer(
        mon(SQUIRTLE, [QUICK_ATTACK, LEER, TACKLE, SPLASH])
            .level(6)
            .xp_to_next(1),
    )?;
    let msg = format!(
        "{:#}",
        b.replace_move(POUND, BUBBLE)
            .turn(QUICK_ATTACK, SPLASH)
            .unwrap_err()
    );
    assert!(msg.contains("POUND is not in the move list"), "{msg}");
    Ok(())
}
#[test]
fn a_choice_for_an_unoffered_move_is_an_error() -> Result<()> {
    let mut b = trainer(squirtle(5))?;
    let msg = format!(
        "{:#}",
        b.decline_move(BUBBLE)
            .turn(QUICK_ATTACK, SPLASH)
            .unwrap_err()
    );
    assert!(msg.contains("unused required choices"), "{msg}");
    Ok(())
}
fn bench(learn: bool) -> Result<()> {
    let reserve = mon(SQUIRTLE, [GROWL, LEER, TACKLE, SPLASH])
        .level(6)
        .xp_to_next(1)
        .item(item::EXP_SHARE);
    let mut b = trainer([mon(MEW, [QUICK_ATTACK]), reserve])?;
    if learn {
        b.replace_move(TACKLE, BUBBLE);
    } else {
        b.decline_move(BUBBLE);
    }
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.after.player.moves, t.before.player.moves);
    assert_eq!(
        b.party(Player, 2)?.moves[2],
        if learn { BUBBLE } else { TACKLE }
    );
    if learn {
        assert_eq!(t.learned_moves, [(2, BUBBLE)]);
    } else {
        assert!(t.learned_moves.is_empty());
    }
    Ok(())
}
#[test]
fn replace_on_the_bench() -> Result<()> {
    bench(true)
}
#[test]
fn decline_on_the_bench() -> Result<()> {
    bench(false)
}
