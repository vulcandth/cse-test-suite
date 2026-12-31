//! RunBattleTowerTrainer sets the rules before the supplied lead battle.
use super::*;

fn lead() -> Mon {
    mon(MEW, [DRAGON_RAGE, SPLASH]).hp(10)
}

fn foe() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}

fn room(tower: bool) -> Result<Battle> {
    let b = Battle::builder(lead(), foe())
        .wallet(100)
        .trainer_reward(8)
        .style(BattleStyle::Switch)
        .bag([(item::POTION, 1)]);
    if tower { b.tower() } else { b }.start()
}

fn rewards(tower: bool) -> Result<(Battle, u32)> {
    let mut b = room(tower)?;
    let start = b.experience(Player, 1)?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(t.messages.contains("GainedExp"), !tower);
    let gain = b.experience(Player, 1)? - start;
    b.finish()?;
    Ok((b, gain))
}

#[test]
fn no_experience() -> Result<()> {
    assert_eq!(rewards(true)?.1, 0);
    Ok(())
}

#[test]
fn a_standard_knockout_gives_experience() -> Result<()> {
    assert_eq!(rewards(false)?.1, 21);
    Ok(())
}

#[test]
fn no_training() -> Result<()> {
    let (b, _) = rewards(true)?;
    assert!(b.training(Player, 1)?.iter().all(|&n| n == 0));
    Ok(())
}

#[test]
fn a_standard_knockout_gives_training() -> Result<()> {
    let (b, _) = rewards(false)?;
    let gain = b.training(Player, 1)?;
    let expected: &[u16] = if gain.len() == 5 {
        &[20, 10, 55, 80, 15]
    } else {
        &[0, 0, 0, 1, 0, 0]
    };
    assert_eq!(gain, expected);
    Ok(())
}

#[test]
fn no_trainer_prize() -> Result<()> {
    assert_eq!(rewards(true)?.0.money()?, 100);
    Ok(())
}

#[test]
fn a_standard_victory_adds_the_trainer_prize() -> Result<()> {
    assert_eq!(rewards(false)?.0.money()?, 260);
    Ok(())
}

fn potion(tower: bool) -> Result<(Battle, Turn)> {
    let mut b = room(tower)?;
    let t = if tower {
        b.expect_refusal(use_item(item::POTION))
            .turn(SPLASH, SPLASH)?
    } else {
        b.turn(use_item(item::POTION), SPLASH)?
    };
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(
        t.after.opponent.pp(SPLASH) + 1,
        t.before.opponent.pp(SPLASH)
    );
    Ok((b, t))
}

#[test]
fn the_bag_stays_closed() -> Result<()> {
    let (b, t) = potion(true)?;
    assert_eq!(b.quantity(item::POTION)?, 1);
    t.messages
        .assert_order(&["BattleText_ItemsCantBeUsedHere", "UsedMoveText"]);
    Ok(())
}

#[test]
fn a_standard_battle_spends_the_potion() -> Result<()> {
    let (b, t) = potion(false)?;
    assert_eq!(b.quantity(item::POTION)?, 0);
    t.messages.assert_absent("ItemsCantBeUsed");
    Ok(())
}

#[test]
fn a_refusal_keeps_the_same_hp() -> Result<()> {
    let (b, _) = potion(true)?;
    assert_eq!((b.player().hp, b.party(Player, 1)?.hp), (10, 10));
    Ok(())
}

#[test]
fn a_standard_battle_allows_healing() -> Result<()> {
    let (b, _) = potion(false)?;
    assert_eq!((b.player().hp, b.party(Player, 1)?.hp), (30, 30));
    Ok(())
}

#[test]
fn a_refusal_allows_a_move_on_the_same_turn() -> Result<()> {
    let (_, t) = potion(true)?;
    assert_eq!(t.messages.moves(), [(Player, SPLASH), (Opponent, SPLASH)]);
    assert_eq!(t.after.player.pp(SPLASH) + 1, t.before.player.pp(SPLASH));
    Ok(())
}

#[test]
fn an_accepted_item_uses_the_turn() -> Result<()> {
    let (_, t) = potion(false)?;
    assert_eq!(t.messages.moves(), [(Opponent, SPLASH)]);
    assert_eq!(t.after.player.pp(SPLASH), t.before.player.pp(SPLASH));
    Ok(())
}

fn run(tower: bool) -> Result<()> {
    let mut b = room(tower)?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages
        .assert_order(&["BattleText_TheresNoEscapeFromTrainerBattle", "UsedMoveText"]);
    assert_eq!(t.messages.moves(), [(Player, SPLASH), (Opponent, SPLASH)]);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.emulator().byte("wNumFleeAttempts")?, 0);
    Ok(())
}

#[test]
fn run_returns_to_the_tower_action_menu() -> Result<()> {
    run(true)
}

#[test]
fn run_returns_to_the_trainer_action_menu() -> Result<()> {
    run(false)
}

fn replacement(tower: bool, style: BattleStyle, offer: Option<Species>) -> Result<()> {
    // Level 64 gives Snorlax over 255 HP. Even the known Gen3 Tower
    // record shift leaves it alive and with a decodable status. The
    // record itself is checked in link::party.
    let setup = Battle::builder(
        [lead(), mon(EEVEE, [GROWL])],
        [foe(), mon(SNORLAX, [SPLASH]).level(64)],
    )
    .style(style);
    let mut b = if tower { setup.tower() } else { setup }.start()?;
    assert_eq!(
        b.emulator().byte("wInBattleTowerBattle")? & 1,
        u8::from(tower)
    );
    if offer.is_some() {
        b.decline_switch();
    }
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.switch_offer, offer);
    assert_eq!(
        t.messages
            .has("BattleText_EnemyIsAboutToUseWillPlayerChangeMon"),
        offer.is_some()
    );
    assert_eq!(t.after.player.species, MEW);
    assert_eq!(t.after.opponent.species, SNORLAX);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn the_tower_overrides_switch_style() -> Result<()> {
    replacement(true, BattleStyle::Switch, None)
}

#[test]
fn the_tower_keeps_set_style() -> Result<()> {
    replacement(true, BattleStyle::Set, None)
}

#[test]
fn a_standard_battle_makes_the_switch_offer() -> Result<()> {
    replacement(false, BattleStyle::Switch, Some(SNORLAX))
}

#[test]
fn a_standard_battle_honors_set_style() -> Result<()> {
    replacement(false, BattleStyle::Set, None)
}
