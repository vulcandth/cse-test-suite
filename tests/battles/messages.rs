//! Compare the actual text callbacks, including their order and arguments.
//! Character rendering and line wrapping happen outside the headless turn.
mod leech_seed;

use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn growl(movement: Move) -> Result<Turn> {
    Battle::new(mon(EEVEE, [movement]), mon(MAGIKARP, [SPLASH]))?.turn(movement, SPLASH)
}

#[test]
fn a_faster_opponent_announces_first() -> Result<()> {
    let t = growl(GROWL)?;
    assert_eq!(t.messages.moves(), [(Opponent, SPLASH), (Player, GROWL)]);
    Ok(())
}
#[test]
fn priority_reverses_the_order_of_announcements() -> Result<()> {
    let t = growl(QUICK_ATTACK)?;
    assert_eq!(
        t.messages.moves(),
        [(Player, QUICK_ATTACK), (Opponent, SPLASH)]
    );
    Ok(())
}
#[test]
fn growl_announces_the_attack_drop_after_the_move() -> Result<()> {
    let t = growl(GROWL)?;
    t.messages.assert_order(&[
        "UsedMoveText",
        "NothingHappenedText",
        "UsedMoveText",
        "BattleCommand_StatDownMessage.stat",
    ]);
    assert_eq!(t.after.opponent.stage(Attack), -1);
    Ok(())
}
#[test]
fn splash_has_no_stat_message() -> Result<()> {
    growl(SPLASH)?
        .messages
        .assert_absent("BattleCommand_StatDownMessage.stat");
    Ok(())
}
#[test]
fn both_splashes_have_their_own_effect_message() -> Result<()> {
    let t = growl(SPLASH)?;
    let count = t
        .messages
        .as_slice()
        .iter()
        .filter(|s| *s == "NothingHappenedText")
        .count();
    assert_eq!(count, 2);
    Ok(())
}
#[test]
fn successive_turns_keep_separate_message_lists() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let first = b.turn(GROWL, SPLASH)?;
    let next = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        next.messages.moves(),
        [(Opponent, SPLASH), (Player, SPLASH)]
    );
    next.messages
        .assert_absent("BattleCommand_StatDownMessage.stat");
    assert_eq!(
        first.messages.moves(),
        [(Opponent, SPLASH), (Player, GROWL)]
    );
    first
        .messages
        .assert_contains("BattleCommand_StatDownMessage.stat");
    Ok(())
}

fn aim(side: Side, roll: u8, miss: bool) -> Result<()> {
    // Thunder Wave has full accuracy in these games. Use the 95% Tackle
    // for the hit/miss pair on both sides and check paralysis separately.
    let mut b = battle(side, mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let t = play(b.accuracy_roll(side, roll), side, TACKLE, SPLASH)?;
    assert_eq!(t.messages.moves()[0], (side, TACKLE));
    assert_eq!(t.messages.has("AttackMissedText"), miss);
    assert_eq!(t.hits.is_empty(), miss);
    Ok(())
}
both_sides!(miss_after_the_attack_announcement, aim(255, true));
both_sides!(hit_omits_the_miss_message, aim(0, false));

fn paralyze(side: Side, target: Species, paralyzed: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [THUNDER_WAVE]), mon(target, [SPLASH]))?;
    let t = play(&mut b, side, THUNDER_WAVE, SPLASH)?;
    assert_eq!(t.messages.has("ParalyzedText"), paralyzed);
    assert_eq!(
        t.after.active(side.other()).status == Status::Paralysis,
        paralyzed
    );
    Ok(())
}
both_sides!(thunder_wave_announces_paralysis, paralyze(EEVEE, true));
both_sides!(
    an_immune_target_has_no_paralysis_text,
    paralyze(ONIX, false)
);

fn paralysis(side: Side, roll: u8, stops: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [TACKLE]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, TACKLE, SPLASH)?;
    assert_eq!(t.messages.has("FullyParalyzedText"), stops);
    assert_eq!(t.messages.moves().contains(&(side, TACKLE)), !stops);
    assert!(t.messages.moves().contains(&(side.other(), SPLASH)));
    Ok(())
}
both_sides!(full_paralysis_skips_the_announcement, paralysis(0, true));
both_sides!(paralysis_can_allow_an_announcement, paralysis(64, false));

fn poison(side: Side, condition: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).status(condition),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    if condition == Status::Poison {
        t.messages
            .assert_order(&["UsedMoveText", "UsedMoveText", "HurtByPoisonText"]);
    } else {
        t.messages.assert_absent("HurtByPoisonText");
    }
    Ok(())
}
both_sides!(poison_after_the_slower_action, poison(Status::Poison));
both_sides!(healthy_user_has_no_poison_message, poison(Status::Healthy));

fn effect(side: Side, attack: Move, target: Species, message: Option<&str>) -> Result<()> {
    let mut b = battle(
        side,
        mon(SQUIRTLE, [attack]).level(20),
        mon(target, [SPLASH]),
    )?;
    let t = play(&mut b, side, attack, SPLASH)?;
    for label in [
        "SuperEffectiveText",
        "NotVeryEffectiveText",
        "DoesntAffectText",
    ] {
        assert_eq!(
            t.messages.has(label),
            message == Some(label),
            "{label} in {:?}",
            t.messages
        );
    }
    Ok(())
}

both_sides!(
    immunity_message,
    effect(TACKLE, GASTLY, Some("DoesntAffectText"))
);
both_sides!(neutral_has_no_immunity_message, effect(TACKLE, EEVEE, None));
both_sides!(
    weakness_message,
    effect(WATER_GUN, CHARMANDER, Some("SuperEffectiveText"))
);
both_sides!(
    neutral_has_no_effectiveness_message,
    effect(WATER_GUN, EEVEE, None)
);
both_sides!(
    resistance_message,
    effect(WATER_GUN, MAGIKARP, Some("NotVeryEffectiveText"))
);
both_sides!(
    double_weakness_has_the_same_message,
    effect(WATER_GUN, GEODUDE, Some("SuperEffectiveText"))
);
both_sides!(
    double_resistance_has_the_same_message,
    effect(WATER_GUN, KINGDRA, Some("NotVeryEffectiveText"))
);

fn faint(hp: u16, ko: bool) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [DRAGON_RAGE]), mon(EEVEE, [SPLASH]).hp(hp))?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.messages.has("BattleText_EnemyMonFainted"), ko);
    assert_eq!(t.messages.moves().contains(&(Opponent, SPLASH)), !ko);
    assert_eq!(t.after.opponent.fainted(), ko);
    Ok(())
}
#[test]
fn a_ko_skips_the_later_announcement() -> Result<()> {
    faint(40, true)
}
#[test]
fn surviving_on_one_hp_has_no_faint_message() -> Result<()> {
    faint(41, false)
}
