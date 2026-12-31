//! One score for the entire battle. The cleared SRAM fixture has no prior opponents.
use super::*;

pub(super) const WIN: LinkScore = LinkScore {
    wins: 1,
    losses: 0,
    draws: 0,
};
pub(super) const LOSS: LinkScore = LinkScore {
    wins: 0,
    losses: 1,
    draws: 0,
};
pub(super) const DRAW: LinkScore = LinkScore {
    wins: 0,
    losses: 0,
    draws: 1,
};

pub(super) fn finish(
    b: &mut LinkBattle,
    side: Side,
    expected: LinkScore,
    other: LinkScore,
) -> Result<()> {
    for console in [Player, Opponent] {
        assert_eq!(b.score(console)?, LinkScore::default());
    }
    b.finish()?;
    for (console, score) in [(side, expected), (side.other(), other)] {
        let id = if console == Player { 0xfefe } else { 0xfe01 };
        assert_eq!(b.score(console)?, score);
        assert_eq!(b.record(console)?, (id, score));
    }
    Ok(())
}

fn forfeit(side: Side, reply: Action) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, Run, reply)?;
    let quits = t.view(side);
    let other = t.view(side.other());
    assert_eq!(quits.exchanges.len(), 1);
    assert_eq!(quits.exchanges[0].sent, LinkAction::Forfeit);
    assert_eq!(other.exchanges[0].received, LinkAction::Forfeit);
    assert!(quits.messages.moves().is_empty());
    assert!(quits.rolls.is_empty());
    quits.messages.assert_has("BattleText_GotAwaySafely");
    for v in [quits, other] {
        assert_eq!(v.before.player.member, v.after.player.member);
    }
    if reply == Run {
        assert_eq!(other.exchanges[0].sent, LinkAction::Forfeit);
        other.messages.assert_has("BattleText_GotAwaySafely");
        assert_eq!(
            (quits.after.outcome, other.after.outcome),
            (Outcome::Draw, Outcome::Draw)
        );
        finish(&mut b, side, DRAW, DRAW)?;
    } else {
        other.messages.assert_has("BattleText_EnemyFled");
        assert_eq!(
            (quits.after.outcome, other.after.outcome),
            (Outcome::Lost, Outcome::Won)
        );
        finish(&mut b, side, LOSS, WIN)?;
    }
    synced(&t);
    Ok(())
}
both_sides!(forfeit_against_an_attack_is_a_loss, forfeit(TACKLE.into()));
both_sides!(
    forfeit_against_a_status_move_is_a_loss,
    forfeit(SPLASH.into())
);

#[test]
fn two_forfeits_record_one_draw_each() -> Result<()> {
    forfeit(Player, Run)
}

fn win(side: Side, cleanup: bool) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE]), mon(SNORLAX, [SPLASH]).hp(1))?;
    let winner = b.party(side, Player, 1)?;
    let loser = b.party(side.other(), Player, 1)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.after.outcome, Outcome::Won);
    assert_eq!(remote.after.outcome, Outcome::Lost);
    local.messages.assert_has("BattleText_EnemyWasDefeated");
    remote.messages.assert_has("LostAgainstText");
    assert_eq!(local.messages.moves(), [(Player, TACKLE)]);
    assert_eq!(remote.after.player.hp, 0);
    synced(&t);
    if cleanup {
        finish(&mut b, side, WIN, LOSS)?;
        assert_eq!(b.party(side, Player, 1)?, winner);
        assert_eq!(b.party(side.other(), Player, 1)?, loser);
    } else {
        assert_eq!(b.party(side, Player, 1)?.pp(TACKLE) + 1, winner.pp(TACKLE));
        assert_eq!(b.party(side.other(), Player, 1)?.hp, 0);
    }
    Ok(())
}
both_sides!(a_knockout_costs_one_pp_and_the_last_hp, win(false));
both_sides!(the_score_survives_while_hp_and_pp_are_restored, win(true));

fn berry(side: Side, held: Item) -> Result<()> {
    let mut b = start(side, wall().item(held), mon(RAICHU, [THUNDER_WAVE]))?;
    let initial = b.party(side, Player, 1)?;
    let t = play(&mut b, side, SPLASH, THUNDER_WAVE)?;
    assert_eq!(t.view(side).after.player.item, item::NO_ITEM);
    let status = if held == item::NO_ITEM {
        Status::Paralysis
    } else {
        Status::Healthy
    };
    assert_eq!(t.view(side).after.player.status, status);
    synced(&t);
    play(&mut b, side, Run, THUNDER_WAVE)?;
    let current = b.party(side, Player, 1)?;
    assert_eq!(current.item, item::NO_ITEM);
    assert_eq!(current.status, status);
    finish(&mut b, side, LOSS, WIN)?;
    assert_eq!(b.party(side, Player, 1)?, initial);
    Ok(())
}
both_sides!(
    cleanup_restores_the_consumed_berry,
    berry(item::PRZCUREBERRY)
);
both_sides!(
    cleanup_cures_paralysis_without_a_berry,
    berry(item::NO_ITEM)
);

#[test]
fn an_unfinished_battle_has_no_score() -> Result<()> {
    let mut b = ready()?;
    let t = b.turn(TACKLE, SPLASH)?;
    for console in [Player, Opponent] {
        assert_eq!(t.view(console).after.outcome, Outcome::InProgress);
        assert_eq!(b.score(console)?, LinkScore::default());
    }
    assert!(b.finish().is_err());
    synced(&t);
    Ok(())
}

#[test]
fn a_second_exit_cannot_repeat_a_win() -> Result<()> {
    let mut b = ready()?;
    b.turn(TACKLE, Run)?;
    finish(&mut b, Player, WIN, LOSS)?;
    assert!(b.finish().is_err());
    assert!(b.turn(TACKLE, TACKLE).is_err());
    assert_eq!(b.score(Player)?, WIN);
    assert_eq!(b.score(Opponent)?, LOSS);
    Ok(())
}
