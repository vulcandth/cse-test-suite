//! Inspect the returned turn after another action has changed the battle.
use super::*;

fn report(side: Side) -> Result<()> {
    let mut b = builder(side, mon(MEW, [TACKLE, SPLASH]), mon(SNORLAX, [SPLASH])).start()?;
    b.accuracy_roll(side, 241);
    let hit = play(&mut b, side, TACKLE, SPLASH)?;
    b.accuracy_roll(side, 242);
    let miss = play(&mut b, side, TACKLE, SPLASH)?;
    let skipped = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        hit.accuracy_checks,
        [AccuracyCheck {
            user: side,
            movement: TACKLE,
            limit: 242,
            roll: 241
        }]
    );
    assert_eq!(
        miss.accuracy_checks,
        [AccuracyCheck {
            user: side,
            movement: TACKLE,
            limit: 242,
            roll: 242
        }]
    );
    assert_eq!(hit.hits.len(), 1);
    assert_eq!(hit.hits[0].hp_after, miss.before.active(side.other()).hp);
    assert!(miss.hits.is_empty());
    assert!(skipped.hits.is_empty() && skipped.accuracy_checks.is_empty());
    assert_eq!(hit.after, miss.before);
    assert_eq!(miss.after, skipped.before);
    hit.messages.assert_absent("AttackMissedText");
    miss.messages.assert_has("AttackMissedText");
    skipped.messages.assert_absent("AttackMissedText");
    Ok(())
}
both_sides!(a_miss_does_not_keep_an_earlier_hit, report());

fn kicks(side: Side) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [DOUBLE_KICK, SPLASH]).level(25),
        mon(SNORLAX, [SPLASH]),
    )
    .start()?;
    let t = play(&mut b, side, DOUBLE_KICK, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    let (a, b) = (t.hits[0], t.hits[1]);
    assert_eq!((a.user, b.user), (side, side));
    assert_eq!((a.movement, b.movement), (DOUBLE_KICK, DOUBLE_KICK));
    assert_eq!(a.hp_before, t.before.active(side.other()).hp);
    assert_eq!(a.hp_after, b.hp_before);
    assert_eq!(b.hp_after, t.after.active(side.other()).hp);
    assert!(a.damage() > 0 && b.damage() > 0);
    Ok(())
}
both_sides!(both_kicks_keep_their_hp_values, kicks());

fn heal(side: Side) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [DRAGON_RAGE, SPLASH]),
        mon(EEVEE, [SPLASH]).hp(66).item(item::BERRY),
    )
    .start()?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    let next = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 40);
    assert_eq!(t.hits[0].hp_after, 26);
    assert_eq!(next.before.active(side.other()).hp, 36);
    assert_eq!(next.before.active(side.other()).item, item::NO_ITEM);
    assert!(next.hits.is_empty());
    Ok(())
}
both_sides!(the_report_separates_damage_from_healing, heal());

#[test]
fn a_failed_escape_keeps_its_own_roll_and_attempt() -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [SPLASH]))?;
    let failed = b.escape_roll(255).turn(Run, SPLASH)?;
    let next = b.escape_roll(0).turn(Run, SPLASH)?;
    assert_eq!(failed.after.outcome, Outcome::InProgress);
    assert_eq!(next.after.outcome, Outcome::Escaped);
    assert_eq!(failed.escape_checks.len(), 1);
    assert_eq!(next.escape_checks.len(), 1);
    let first = failed.escape_checks[0];
    let second = next.escape_checks[0];
    assert_eq!((first.attempt, first.roll), (1, 255));
    assert_eq!((second.attempt, second.roll), (2, 0));
    assert_eq!(first.limit, if crate::GEN == 2 { 43 } else { 42 });
    assert_eq!(second.limit, first.limit + 30);
    failed
        .messages
        .assert_order(&["CantEscape", "UsedMoveText"]);
    next.messages.assert_absent("CantEscape");
    Ok(())
}

#[test]
fn a_second_throw_does_not_overwrite_the_first() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1), (item::MASTER_BALL, 1)])
        .start()?;
    if crate::GEN == 2 {
        b.catch_roll(255);
    }
    let failed = b
        .shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    let caught = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    b.finish()?;
    let first = failed.capture.expect("first throw");
    let last = caught.capture.expect("second throw");
    assert_eq!(first.ball, item::POKE_BALL);
    assert!(!first.caught);
    assert_eq!(
        first.checks,
        [ShakeCheck {
            roll: 255,
            limit: if crate::GEN == 2 { 126 } else { 125 }
        }]
    );
    assert_eq!(last.ball, item::MASTER_BALL);
    assert!(last.caught && last.checks.is_empty());
    failed
        .messages
        .assert_order(&["ItemUsed", "BallBrokeFree", "UsedMoveText"]);
    caught
        .messages
        .assert_order(&["ItemUsed", "GotchaMonWasCaught"]);
    Ok(())
}
