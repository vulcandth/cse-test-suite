use crate::support::prelude::*;

fn attacker() -> Mon {
    mon(MEW, [EXPLOSION])
}

fn target() -> Mon {
    mon(EEVEE, [SPLASH]).hp(1)
}

fn reserve() -> Mon {
    mon(MAGIKARP, [SPLASH])
}

#[test]
fn a_lone_player_reserve_wins_the_battle() -> Result<()> {
    let mut b = Battle::new([attacker(), reserve()], target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(t.after.player.slot, 1);
    Ok(())
}

#[test]
fn a_lone_opponent_reserve_wins_the_battle() -> Result<()> {
    let mut b = Battle::new(attacker(), [target(), reserve()])?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn a_wild_double_knockout_ends_in_a_loss() -> Result<()> {
    let mut b = Battle::wild(attacker(), target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn a_live_reserve_wins_a_wild_double_knockout() -> Result<()> {
    let mut b = Battle::wild([attacker(), reserve()], target())?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    t.messages.assert_absent("UseNextMon");
    assert_eq!(t.after.outcome, Outcome::Won);
    Ok(())
}

#[test]
fn both_teams_choose_a_reserve() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), reserve(), mon(JOLTEON, [SPLASH])],
    )?;
    let t = b
        .send_in(Player, 3)
        .send_in(Opponent, 3)
        .turn(EXPLOSION, SPLASH)?;
    assert_eq!(
        (t.after.player.species, t.after.opponent.species),
        (SNORLAX, JOLTEON)
    );
    Ok(())
}

#[test]
fn both_teams_default_to_the_first_live_reserve() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), reserve(), mon(JOLTEON, [SPLASH])],
    )?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!((t.after.player.slot, t.after.opponent.slot), (2, 2));
    Ok(())
}

#[test]
fn the_two_new_members_act_on_the_next_turn() -> Result<()> {
    let mut b = Battle::new(
        [attacker(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [DRAGON_RAGE])],
    )?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert!(t.hits_by(Opponent).next().is_none());
    let next = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(next.first, Opponent);
    assert_eq!(next.hits[0].damage(), 40);
    assert_eq!(
        next.after.player.pp(SPLASH) + 1,
        next.before.player.pp(SPLASH)
    );
    Ok(())
}

#[test]
fn a_double_knockout_skips_the_switch_offer() -> Result<()> {
    let mut b = Battle::builder(
        [attacker(), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [SPLASH])],
    )
    .style(BattleStyle::Switch)
    .start()?;
    let t = b.turn(EXPLOSION, SPLASH)?;
    assert_eq!(t.switch_offer, None);
    Ok(())
}

#[test]
fn a_single_knockout_gives_the_switch_offer() -> Result<()> {
    let mut b = Battle::builder(
        [mon(MEW, [DRAGON_RAGE]), reserve(), mon(SNORLAX, [SPLASH])],
        [target(), mon(JOLTEON, [SPLASH])],
    )
    .style(BattleStyle::Switch)
    .start()?;
    let t = b.decline_switch().turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.switch_offer, Some(JOLTEON));
    Ok(())
}
