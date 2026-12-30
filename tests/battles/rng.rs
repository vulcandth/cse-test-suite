use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn paralysis(side: Side, roll: u8, stage: i8) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}
both_sides!(full_paralysis_on_roll_62, paralysis(62, 0));
core_only! {
    both_sides!(paralyzed_user_can_act_on_roll_63, paralysis(63, 2));
}
gen3_only! {
    both_sides!(
        full_paralysis_on_roll_63,
        paralysis(63, 0),
        ignore_both = "Gen3 retains the 63/256 Crystal threshold. See docs/regressions.md."
    );
}
both_sides!(paralyzed_user_can_act_on_roll_64, paralysis(64, 2));

fn critical(side: Side, roll: u8, expected: bool) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.damage_roll(side, 179).critical_roll(side, roll),
        side,
        TACKLE,
        SPLASH,
    )?;
    assert_eq!(t.hits[0].critical, expected);
    Ok(())
}
both_sides!(
    damage_roll_does_not_use_the_critical_hit_value,
    critical(0, true)
);
both_sides!(
    the_same_damage_roll_allows_an_ordinary_hit,
    critical(255, false)
);

const HIT: &str = "BattleCommand_CheckHit.skip_brightpowder";
const CRITICAL: &str = "BattleCommand_Critical.Tally";
const DAMAGE: &str = "BattleCommand_DamageVariation.loop";
fn ordered(side: Side, rolls: [u8; 2], user: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [TACKLE]), mon(SNORLAX, [TACKLE]))?;
    let t = play(
        b.roll_for(HIT, rolls[0]).roll_for(HIT, rolls[1]),
        side,
        TACKLE,
        TACKLE,
    )?;
    assert_eq!(
        t.accuracy_checks.iter().map(|c| c.roll).collect::<Vec<_>>(),
        rolls
    );
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].user, if user { side } else { side.other() });
    Ok(())
}
both_sides!(
    equal_limits_use_the_values_in_order,
    ordered([242, 241], false)
);
both_sides!(
    reversing_the_values_changes_the_target,
    ordered([241, 242], true)
);

#[test]
fn inspection_keeps_the_emulator_at_the_same_instant() -> Result<()> {
    let b = Battle::new(mon(PIKACHU, [TACKLE]), mon(EEVEE, [SPLASH]))?;
    let start = b.emulator().elapsed_dots();
    b.party(Player, 1)?;
    b.fight_menu(Player)?;
    b.check_action(Opponent, SPLASH)?;
    assert_eq!(b.emulator().elapsed_dots(), start);
    Ok(())
}
#[test]
fn fresh_battles_replay_the_same_seed() -> Result<()> {
    let setup = Battle::builder(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH])).seed(12345);
    let mut a = setup.clone().start()?;
    let mut b = setup.start()?;
    let mut previous = Vec::new();
    for _ in 0..3 {
        let turn = a.turn(TACKLE, SPLASH)?;
        assert_eq!(turn, b.turn(TACKLE, SPLASH)?);
        assert_ne!(turn.random_checks, previous);
        previous = turn.random_checks;
    }
    Ok(())
}
#[test]
fn changing_the_seed_changes_the_stream() -> Result<()> {
    let setup = Battle::builder(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]));
    let a = setup.clone().seed(12345).start()?.turn(TACKLE, SPLASH)?;
    let b = setup.seed(5678).start()?.turn(TACKLE, SPLASH)?;
    assert_ne!(a.random_checks, b.random_checks);
    Ok(())
}
fn paralyzed() -> Result<Battle> {
    Battle::new(
        mon(EEVEE, [SWORDS_DANCE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )
}
#[test]
fn an_optional_byte_can_stop_the_move() -> Result<()> {
    let t = paralyzed()?
        .optional_rolls([62, 64])
        .turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.optional_rolls, [62]);
    assert_eq!(t.after.player.stage(Attack), 0);
    Ok(())
}
#[test]
fn a_required_byte_takes_priority_over_an_optional_byte() -> Result<()> {
    let t = paralyzed()?
        .optional_rolls([62])
        .rolls([64])
        .turn(SWORDS_DANCE, SPLASH)?;
    assert!(t.optional_rolls.is_empty());
    assert_eq!(t.after.player.stage(Attack), 2);
    Ok(())
}
#[test]
fn an_unused_optional_byte_expires_at_the_end_of_the_turn() -> Result<()> {
    let mut b = paralyzed()?;
    b.optional_rolls([64, 62]).turn(SWORDS_DANCE, SPLASH)?;
    let t = b.optional_rolls([64]).turn(SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.optional_rolls, [64]);
    assert_eq!(t.after.player.stage(Attack), 4);
    Ok(())
}
fn tackle() -> Result<Battle> {
    Battle::new(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))
}
#[test]
fn scoped_checks_do_not_use_optional_bytes() -> Result<()> {
    let t = tackle()?
        .optional_rolls([0, 1, 2])
        .critical_roll(Player, 255)
        .damage_roll(Player, 255)
        .accuracy_roll(Player, 241)
        .turn(TACKLE, SPLASH)?;
    assert!(t.optional_rolls.is_empty());
    assert_eq!(t.hits.len(), 1);
    Ok(())
}
#[test]
fn optional_callers_record_the_order_of_use() -> Result<()> {
    let t = tackle()?
        .optional_roll_for(DAMAGE, 179)
        .optional_roll_for(CRITICAL, 0)
        .turn(TACKLE, SPLASH)?;
    let used = t
        .random_checks
        .iter()
        .map(|c| (c.caller.as_str(), c.roll))
        .collect::<Vec<_>>();
    assert_eq!(used, [(CRITICAL, 0), (DAMAGE, 179), (HIT, 0)]);
    assert!(t.hits[0].critical);
    Ok(())
}
#[test]
fn a_required_caller_has_priority_over_an_optional_caller() -> Result<()> {
    let t = tackle()?
        .optional_roll_for(CRITICAL, 0)
        .roll_for(CRITICAL, 255)
        .turn(TACKLE, SPLASH)?;
    assert!(!t.hits[0].critical);
    Ok(())
}
#[test]
fn an_unused_optional_caller_expires_at_the_end_of_the_turn() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH, TACKLE]), mon(SNORLAX, [SPLASH]))?;
    b.optional_roll_for(HIT, 255).turn(SPLASH, SPLASH)?;
    let t = b.optional_roll_for(HIT, 0).turn(TACKLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    Ok(())
}
#[test]
fn an_accuracy_check_does_not_use_the_optional_value_for_a_flinch() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [HEADBUTT]), mon(SNORLAX, [SWORDS_DANCE]))
        .stage(Player, Accuracy, -1)
        .start()?;
    let t = b
        .optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0)
        .accuracy_roll(Player, 190)
        .turn(HEADBUTT, SWORDS_DANCE)?;
    assert_eq!(t.accuracy_checks[0].roll, 190);
    assert_eq!(t.after.opponent.stage(Attack), 0);
    Ok(())
}
