//! Both last members faint. Keep the result separate from the text order.
use crate::support::{
    prelude::*,
    sides::{both_sides, builder, play},
};

#[derive(Clone, Copy)]
enum Room {
    Trainer,
    Tower,
}

use Room::*;

fn pair(side: Side, cause: Move, room: Room) -> Result<(Battle, Turn)> {
    let user = match cause {
        STRUGGLE => mon(RAICHU, [TACKLE]).pp(TACKLE, 0),
        PERISH_SONG => mon(RAICHU, [PERISH_SONG, SPLASH]),
        _ => mon(RAICHU, [cause]),
    };
    let other = if cause == DESTINY_BOND {
        TACKLE
    } else {
        SPLASH
    };
    let setup = builder(side, user.hp(1), mon(SNORLAX, [other]).hp(1))
        .trainer_reward(8)
        .wallet(100);
    let mut b = match room {
        Trainer => setup,
        Tower => setup.tower(),
    }
    .start()?;
    if cause == TAKE_DOWN {
        b.accuracy_roll(side, 0);
    }
    let mut t = play(&mut b, side, cause, other)?;
    if cause == PERISH_SONG {
        for _ in 0..3 {
            assert_eq!(t.after.outcome, Outcome::InProgress);
            t = b.turn(SPLASH, SPLASH)?;
        }
    }
    assert_eq!(t.first, side);
    assert!(t.after.player.fainted() && t.after.opponent.fainted());
    Ok((b, t))
}

fn result(side: Side, cause: Move, room: Room) -> Result<()> {
    let (mut b, t) = pair(side, cause, room)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    assert_eq!(b.emulator().byte("wBattleResult")? & 15, 1);
    t.messages.assert_absent("TiedAgainstText");
    t.messages.assert_absent("GainedExp");
    assert_eq!(b.finish()?.money, 100);
    assert_eq!(b.emulator().byte("wBattleMode")?, 0);
    assert!(b.party(Player, 1)?.fainted());
    Ok(())
}

fn order(side: Side, cause: Move) -> Result<()> {
    let (_, t) = pair(side, cause, Trainer)?;

    let first = match (crate::GEN, cause) {
        (2, PERISH_SONG) => Player,
        (3, PERISH_SONG) => side,
        (_, EXPLOSION | SELFDESTRUCT) => side.other(),
        (2, DESTINY_BOND) => side,
        (3, DESTINY_BOND) => side.other(),
        (2, _) => side.other(),
        _ => side,
    };
    faint_order(t, first)
}

// Change only which member sang. The listener moves first this time.
fn slow_singer(side: Side) -> Result<()> {
    let mut b = builder(
        side,
        mon(SNORLAX, [PERISH_SONG, SPLASH]).hp(1),
        mon(RAICHU, [SPLASH]).hp(1),
    )
    .start()?;
    play(&mut b, side, PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        assert_eq!(b.turn(SPLASH, SPLASH)?.after.outcome, Outcome::InProgress);
    }
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.outcome, Outcome::Lost);
    assert!(t.after.player.fainted() && t.after.opponent.fainted());
    faint_order(
        t,
        if crate::GEN == 2 {
            Player
        } else {
            side.other()
        },
    )
}

both_sides!(
    slower_perish_song_user,
    slow_singer(),
    ignore_gen3_player = "Perish Song announces the player first. See docs/regressions.md."
);

fn faint_order(t: Turn, first: Side) -> Result<()> {
    let messages: Vec<_> = t
        .messages
        .as_slice()
        .iter()
        .filter_map(|s| match s.as_str() {
            "BattleText_MonFainted" => Some(Player),
            "BattleText_EnemyMonFainted" => Some(Opponent),
            _ => None,
        })
        .collect();
    assert_eq!(messages, [first, first.other()]);
    Ok(())
}

macro_rules! last_pair {
    ($($name:ident: $cause:ident $(, $ignore:ident = $reason:literal)?);+ $(;)?) => {$(
        mod $name {
            use super::*;
            both_sides!(trainer_loss, result($cause, Trainer));
            both_sides!(tower_loss, result($cause, Tower));
            both_sides!(faint_messages, order($cause) $(, $ignore = $reason)?);
        }
    )+};
}

last_pair! {
    explosion: EXPLOSION;
    selfdestruct: SELFDESTRUCT;
    double_edge: DOUBLE_EDGE,
        ignore_gen3 = "The target faints before the recoil user. See docs/regressions.md.";
    take_down: TAKE_DOWN,
        ignore_gen3 = "The target faints before the recoil user. See docs/regressions.md.";
    struggle: STRUGGLE,
        ignore_gen3 = "The target faints before the recoil user. See docs/regressions.md.";
    destiny_bond: DESTINY_BOND,
        ignore_gen3 = "The Destiny Bond user faints before the attacker. See docs/regressions.md.";
    perish_song: PERISH_SONG,
        ignore_gen3_opponent = "Perish Song announces the player first. See docs/regressions.md.";
}

fn residual(side: Side, status: Status, hp: u16, room: Room) -> Result<Turn> {
    let setup = builder(
        side,
        mon(RAICHU, [SPLASH]).status(status).hp(hp),
        mon(SNORLAX, [SPLASH]).status(status).hp(1),
    );
    let mut b = match room {
        Trainer => setup,
        Tower => setup.tower(),
    }
    .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, side);
    Ok(t)
}

fn last(side: Side, status: Status, room: Room) -> Result<()> {
    let t = residual(side, status, 1, room)?;
    assert_eq!(t.after.active(side).hp, 0);
    assert_eq!(t.after.active(side.other()).hp, 1);
    assert_eq!(
        t.after.outcome,
        if side == Player {
            Outcome::Lost
        } else {
            Outcome::Won
        }
    );
    Ok(())
}

fn announced(side: Side, status: Status, hp: u16) -> Result<()> {
    let t = residual(side, status, hp, Trainer)?;
    let expected = if hp == 1 && crate::GEN == 2 { 1 } else { 2 };
    assert_eq!(t.messages.moves().len(), expected);
    Ok(())
}

both_sides!(
    poison_ends_the_battle_at_the_first_faint,
    last(Status::Poison, Trainer)
);
both_sides!(
    burn_ends_the_battle_at_the_first_faint,
    last(Status::Burn, Trainer)
);
both_sides!(
    toxic_ends_the_battle_at_the_first_faint,
    last(Status::Toxic, Trainer)
);
both_sides!(
    tower_poison_stops_at_the_first_faint,
    last(Status::Poison, Tower)
);
both_sides!(
    tower_burn_stops_at_the_first_faint,
    last(Status::Burn, Tower)
);
both_sides!(
    tower_toxic_stops_at_the_first_faint,
    last(Status::Toxic, Tower)
);
both_sides!(
    toxic_at_one_hp,
    announced(Status::Toxic, 1),
    ignore_gen3 =
        "Status damage ends the battle before the second action. See docs/regressions.md."
);
both_sides!(toxic_with_hp_to_spare, announced(Status::Toxic, 80));
both_sides!(
    poison_at_one_hp,
    announced(Status::Poison, 1),
    ignore_gen3 =
        "Status damage ends the battle before the second action. See docs/regressions.md."
);
both_sides!(
    burn_at_one_hp,
    announced(Status::Burn, 1),
    ignore_gen3 =
        "Status damage ends the battle before the second action. See docs/regressions.md."
);
both_sides!(poison_with_hp_to_spare, announced(Status::Poison, 80));
both_sides!(burn_with_hp_to_spare, announced(Status::Burn, 80));
