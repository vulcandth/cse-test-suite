use super::*;

// Cal switches on the lowest 50 byte values for these matchups. On both
// historical controls the HP test can reject a reserve before that draw.
fn battle(reserve: Mon) -> Result<Battle> {
    Battle::builder(mon(CHARIZARD, [SPLASH]), [mon(PARASECT, [TACKLE]), reserve])
        .trainer(trainer::CAL)
        .start()
}

#[test]
fn switches_out_of_a_double_weakness_for_a_resistant_target() -> Result<()> {
    let mut b = battle(mon(GOLEM, [ROCK_SLIDE]))?;
    b.optional_roll_for("SwitchSometimes", 49);
    decision(&mut b, switch(2))?;
    Ok(())
}

#[test]
fn an_equally_weak_reserve_stays_on_the_bench() -> Result<()> {
    let mut b = battle(mon(PARASECT, [TACKLE]))?;
    decision(&mut b, TACKLE)?;
    Ok(())
}

#[test]
fn the_trainer_uses_a_live_reserve_after_a_knockout() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [QUICK_ATTACK]),
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH])],
    )?;
    b.turn(QUICK_ATTACK, Auto)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(())
}

#[test]
fn no_reserve_ends_the_battle() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [QUICK_ATTACK]), mon(EEVEE, [SPLASH]).hp(1))?;
    b.turn(QUICK_ATTACK, Auto)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

fn decline(b: &mut Battle, movement: Move) -> Result<()> {
    let t = b
        .optional_roll_for("SwitchSometimes", 50)
        .turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(movement.into()));
    assert_eq!(t.after.opponent.slot, 1);
    // An earlier exit would leave the same member on the field.
    let draw = t
        .random_checks
        .iter()
        .find(|r| r.caller == "SwitchSometimes");
    assert_eq!(draw.map(|r| r.roll), Some(50));
    Ok(())
}

#[test]
fn the_trainer_can_decline_the_same_switch() -> Result<()> {
    let mut b = optional_switch()?;
    decline(&mut b, EARTHQUAKE)
}

fn optional_switch() -> Result<Battle> {
    Battle::builder(
        mon(GYARADOS, [SPLASH]),
        [mon(DIGLETT, [EARTHQUAKE]), mon(PIKACHU, [THUNDER])],
    )
    .trainer(trainer::CAL)
    .start()
}

#[test]
fn the_trainer_can_accept_a_better_matchup() -> Result<()> {
    let mut b = optional_switch()?;
    b.optional_roll_for("SwitchSometimes", 49);
    decision(&mut b, switch(2))
}

// Both reserves know the same attack. Only the defensive matchup changes.
fn replacement(user: Species, attack: Move, slots: [Species; 2], expected: Species) -> Result<()> {
    let mut b = Battle::new(
        mon(user, [attack]),
        [
            mon(EEVEE, [TACKLE]).hp(1),
            mon(slots[0], [TACKLE]),
            mon(slots[1], [TACKLE]),
        ],
    )?;
    b.turn(attack, Auto)?;
    assert!(b.party(Opponent, 1)?.fainted());
    assert_eq!(b.opponent().species, expected);
    Ok(())
}

#[test]
fn fire_selects_resistant_golem_in_slot_two() -> Result<()> {
    replacement(CHARMANDER, EMBER, [GOLEM, PARASECT], GOLEM)
}

#[test]
fn fire_selects_resistant_golem_in_slot_three() -> Result<()> {
    replacement(CHARMANDER, EMBER, [PARASECT, GOLEM], GOLEM)
}

#[test]
fn water_selects_resistant_parasect_in_slot_two() -> Result<()> {
    replacement(SQUIRTLE, WATER_GUN, [PARASECT, GOLEM], PARASECT)
}

#[test]
fn water_selects_resistant_parasect_in_slot_three() -> Result<()> {
    replacement(SQUIRTLE, WATER_GUN, [GOLEM, PARASECT], PARASECT)
}

#[test]
fn a_different_roll_lets_parasect_stay_in() -> Result<()> {
    let mut b = battle(mon(GOLEM, [ROCK_SLIDE]))?;
    decline(&mut b, TACKLE)
}

// Level 100 Golem with 30 HP IVs or maximum DVs has exactly 300 HP.
fn quarter(hp: u16, switches: bool) -> Result<()> {
    let golem = mon(GOLEM, [ROCK_SLIDE]).level(100).hp(hp);
    let golem = if crate::GEN == 3 {
        golem.ivs([30; 6])
    } else {
        golem
    };
    let mut b = battle(golem)?;
    assert_eq!(b.party(Opponent, 2)?.max_hp, 300);
    let t = b
        .optional_roll_for("SwitchSometimes", 49)
        .turn(SPLASH, Auto)?;
    let expected = if switches { switch(2) } else { TACKLE.into() };
    assert_eq!(t.opponent_action, Some(expected));
    assert_eq!(t.after.opponent.slot, if switches { 2 } else { 1 });
    assert_eq!(
        t.random_checks
            .iter()
            .any(|r| r.caller == "SwitchSometimes"),
        switches
    );
    Ok(())
}

#[test]
fn one_hp_below_one_quarter_prevents_the_switch() -> Result<()> {
    quarter(74, false)
}

#[test]
fn exactly_one_quarter_permits_the_switch() -> Result<()> {
    quarter(75, true)
}

#[test]
fn one_hp_above_one_quarter_permits_the_switch() -> Result<()> {
    quarter(76, true)
}

#[test]
fn the_high_hp_byte_counts_toward_the_switch() -> Result<()> {
    quarter(256, true)
}

#[test]
fn the_incoming_member_takes_the_attack_after_a_switch() -> Result<()> {
    let mut b = Battle::builder(
        mon(CHARIZARD, [DRAGON_RAGE]),
        [mon(PARASECT, [TACKLE]), mon(GOLEM, [ROCK_SLIDE])],
    )
    .trainer(trainer::CAL)
    .start()?;
    let t = b
        .optional_roll_for("SwitchSometimes", 49)
        .turn(DRAGON_RAGE, Auto)?;
    assert_eq!(t.opponent_action, Some(switch(2)));
    assert_eq!(t.first, Opponent);
    assert_eq!(t.after_first.opponent.species, GOLEM);
    assert_eq!(t.after_first.opponent.hp, t.after.opponent.hp + 40);
    assert_eq!(b.party(Opponent, 1)?.hp, t.before.opponent.hp);
    Ok(())
}

// On the final Perish Song count, Cal uses the highest switch probability.
// Unlike the ordinary matchup, the *low* 50 draws now keep the lead in.
fn perish(roll: u8, expected: Action) -> Result<()> {
    let mut b = Battle::builder(
        [mon(LAPRAS, [PERISH_SONG, SPLASH]), mon(MEW, [SPLASH])],
        [mon(ELECTRODE, [SPLASH]), mon(EEVEE, [SPLASH])],
    )
    .trainer(trainer::CAL)
    .start()?;
    b.turn(PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.opponent().perish_count, 1);
    let t = b.ai_switch_rolls([roll]).turn(switch(2), Auto)?;
    assert_eq!(t.opponent_action, Some(expected));
    assert_eq!(b.party(Opponent, 1)?.fainted(), expected == SPLASH.into());
    assert_eq!(b.opponent().slot, 2);
    assert_eq!(b.opponent().perish_count, 0);
    Ok(())
}
#[test]
fn a_roll_of_49_keeps_the_lead_in_at_perish_count_one() -> Result<()> {
    perish(49, SPLASH.into())
}
#[test]
fn a_roll_of_50_switches_at_perish_count_one() -> Result<()> {
    perish(50, switch(2))
}
