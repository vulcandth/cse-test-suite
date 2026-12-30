use crate::support::prelude::*;
use BattleStyle::{Set, Switch};

fn lead() -> Mon {
    mon(MEW, [QUICK_ATTACK, SPLASH])
}
fn reserve() -> Mon {
    mon(EEVEE, [TACKLE])
}
fn enemies() -> [Mon; 2] {
    [mon(MAGIKARP, [SPLASH]).hp(1), mon(SNORLAX, [SPLASH])]
}
fn battle(style: BattleStyle) -> Result<Battle> {
    Battle::builder([lead(), reserve()], enemies())
        .style(style)
        .start()
}
fn decline(style: BattleStyle) -> Result<Battle> {
    let mut b = battle(style)?;
    b.decline_switch().turn(QUICK_ATTACK, SPLASH)?;
    Ok(b)
}
fn accept(style: BattleStyle) -> Result<Battle> {
    let mut b = battle(style)?;
    b.switch_on_offer(2).turn(QUICK_ATTACK, SPLASH)?;
    Ok(b)
}

#[test]
fn switch_names_the_next_opponent() -> Result<()> {
    let mut b = battle(Switch)?;
    let t = b.decline_switch().turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.switch_offer, Some(SNORLAX));
    t.messages.assert_contains("EnemyIsAboutToUse");
    Ok(())
}

#[test]
fn set_skips_the_prompt() -> Result<()> {
    let mut b = battle(Set)?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn switch_allows_a_new_member() -> Result<()> {
    let b = accept(Switch)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn declining_switch_keeps_the_lead() -> Result<()> {
    let b = decline(Switch)?;
    assert_eq!(b.player().slot, 1);
    Ok(())
}

#[test]
fn an_offer_does_not_cost_a_second_turn() -> Result<()> {
    let b = accept(Switch)?;
    assert_eq!(b.state().turns, 1);
    Ok(())
}

#[test]
fn set_requires_a_second_turn_for_a_free_choice() -> Result<()> {
    let mut b = battle(Set)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.state().turns, 2);
    Ok(())
}

#[test]
fn only_one_player_member_skips_the_offer() -> Result<()> {
    let mut b = Battle::builder(lead(), enemies()).style(Switch).start()?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn a_fainted_reserve_does_not_count() -> Result<()> {
    let mut b = Battle::builder([lead(), reserve().hp(0)], enemies())
        .style(Switch)
        .start()?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn the_last_opponent_gives_no_offer() -> Result<()> {
    let mut b = Battle::builder([lead(), reserve()], mon(EEVEE, [SPLASH]).hp(1))
        .style(Switch)
        .start()?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn a_live_opponent_gives_no_offer() -> Result<()> {
    let mut b = battle(Switch)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn the_player_can_select_the_third_slot() -> Result<()> {
    let mut b = Battle::builder([lead(), reserve(), mon(PIKACHU, [SPLASH])], enemies())
        .style(Switch)
        .start()?;
    b.switch_on_offer(3).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.player().species, PIKACHU);
    Ok(())
}

#[test]
fn the_second_slot_stays_on_the_bench() -> Result<()> {
    let mut b = Battle::builder([lead(), reserve(), mon(PIKACHU, [SPLASH])], enemies())
        .style(Switch)
        .start()?;
    b.switch_on_offer(3).turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.species, EEVEE);
    Ok(())
}

#[test]
fn the_new_member_can_move_on_the_next_turn() -> Result<()> {
    let mut b = accept(Switch)?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert_eq!(t.before.player.pp(TACKLE) - t.after.player.pp(TACKLE), 1);
    Ok(())
}

#[test]
fn the_old_member_cannot_use_its_move_from_the_bench() -> Result<()> {
    let b = accept(Switch)?;
    assert!(b.check_action(Player, QUICK_ATTACK).is_err());
    Ok(())
}
