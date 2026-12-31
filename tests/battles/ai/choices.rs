use super::*;

fn choose(foe: Mon, expected: Move) -> Result<()> {
    let mut b = Battle::new(player(), foe)?;
    decision(&mut b, expected)
}

#[test]
fn the_only_move_is_used() -> Result<()> {
    choose(mon(EEVEE, [DRAGON_RAGE]), DRAGON_RAGE)
}

#[test]
fn a_single_empty_move_forces_struggle() -> Result<()> {
    choose(mon(EEVEE, [DRAGON_RAGE]).pp(DRAGON_RAGE, 0), STRUGGLE)
}

#[test]
fn the_first_slot_is_unusable_at_zero_pp() -> Result<()> {
    choose(mon(EEVEE, [TACKLE, GROWL]).pp(TACKLE, 0), GROWL)
}

#[test]
fn the_second_slot_is_unusable_at_zero_pp() -> Result<()> {
    choose(mon(EEVEE, [TACKLE, GROWL]).pp(GROWL, 0), TACKLE)
}

#[test]
fn all_four_empty_slots_force_struggle() -> Result<()> {
    choose(
        mon(EEVEE, [TACKLE, GROWL, LEER, SPLASH])
            .pp(TACKLE, 0)
            .pp(GROWL, 0)
            .pp(LEER, 0)
            .pp(SPLASH, 0),
        STRUGGLE,
    )
}

#[test]
fn the_last_usable_move_can_be_in_slot_four() -> Result<()> {
    choose(
        mon(EEVEE, [TACKLE, GROWL, LEER, SPLASH])
            .pp(TACKLE, 0)
            .pp(GROWL, 0)
            .pp(LEER, 0),
        SPLASH,
    )
}

fn wild(roll: u8, expected: Move) -> Result<()> {
    let mut b = Battle::wild(player(), mon(RATTATA, [GROWL, TACKLE, SPLASH, LEER]))?;
    b.ai_move_rolls([roll]);
    decision(&mut b, expected)
}

#[test]
fn roll_zero_selects_the_first_wild_move() -> Result<()> {
    wild(0, GROWL)
}

#[test]
fn roll_one_selects_the_second_wild_move() -> Result<()> {
    wild(1, TACKLE)
}

#[test]
fn roll_two_selects_the_third_wild_move() -> Result<()> {
    wild(2, SPLASH)
}

#[test]
fn roll_three_selects_the_fourth_wild_move() -> Result<()> {
    wild(3, LEER)
}

#[test]
fn an_empty_slot_requires_another_roll() -> Result<()> {
    let mut b = Battle::wild(player(), mon(RATTATA, [TACKLE, SPLASH]))?;
    b.ai_move_rolls([3, 1]);
    decision(&mut b, SPLASH)?;
    Ok(())
}

#[test]
fn an_occupied_slot_accepts_the_first_roll() -> Result<()> {
    let mut b = Battle::wild(player(), mon(RATTATA, [TACKLE, SPLASH]))?;
    b.ai_move_rolls([0]);
    decision(&mut b, TACKLE)?;
    Ok(())
}

#[test]
fn an_auto_move_spends_one_pp() -> Result<()> {
    let mut b = Battle::new(player(), mon(RATTATA, [TACKLE]))?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(
        t.after.opponent.pp(TACKLE),
        t.before.opponent.pp(TACKLE) - 1
    );
    Ok(())
}

#[test]
fn the_unused_move_keeps_its_pp() -> Result<()> {
    let mut b = Battle::wild(player(), mon(RATTATA, [TACKLE, LEER]))?;
    let t = b.ai_move_rolls([1]).turn(SPLASH, Auto)?;
    assert_eq!(t.after.opponent.pp(TACKLE), t.before.opponent.pp(TACKLE));
    Ok(())
}

#[test]
fn a_charge_turn_needs_no_second_choice() -> Result<()> {
    let mut b = Battle::new(player(), mon(EEVEE, [DIG]))?;
    b.turn(SPLASH, Auto)?;
    decision(&mut b, Continue)?;
    Ok(())
}

#[test]
fn a_normal_move_needs_a_fresh_choice() -> Result<()> {
    let mut b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    b.turn(SPLASH, Auto)?;
    decision(&mut b, TACKLE)?;
    Ok(())
}

#[test]
fn struggle_starts_after_the_last_pp() -> Result<()> {
    let mut b = Battle::new(player(), mon(EEVEE, [TACKLE]).pp(TACKLE, 1))?;
    b.turn(SPLASH, Auto)?;
    decision(&mut b, STRUGGLE)?;
    Ok(())
}

#[test]
fn one_more_pp_still_allows_the_attack() -> Result<()> {
    let mut b = Battle::new(player(), mon(EEVEE, [TACKLE]).pp(TACKLE, 2))?;
    b.turn(SPLASH, Auto)?;
    decision(&mut b, TACKLE)?;
    Ok(())
}

// Empty slots, spent PP and the top two PP Up bits are independent.
fn drawn_after_empty(ups: u8, pp: u8, selected: Move) -> Result<()> {
    let foe = mon(RATTATA, [TACKLE, LEER])
        .pp_ups(TACKLE, ups)
        .pp(TACKLE, pp);
    let mut b = Battle::wild(player(), foe)?;
    let rolls: &[u8] = if pp == 0 { &[0, 1] } else { &[0] };
    let t = b.ai_move_rolls(rolls.iter().copied()).turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(selected.into()));
    assert_eq!(t.after.opponent.pp_ups(TACKLE), ups);
    assert_eq!(t.after.opponent.pp(TACKLE), 0);
    Ok(())
}

#[test]
fn wild_retries_a_spent_move() -> Result<()> {
    drawn_after_empty(0, 0, LEER)
}
#[test]
fn wild_retries_a_spent_move_with_three_pp_ups() -> Result<()> {
    drawn_after_empty(3, 0, LEER)
}
#[test]
fn wild_can_spend_the_last_pp_with_three_pp_ups() -> Result<()> {
    drawn_after_empty(3, 1, TACKLE)
}
#[test]
fn trainer_retries_a_spent_move_with_three_pp_ups() -> Result<()> {
    let mut b = Battle::new(
        player(),
        mon(EEVEE, [TACKLE, LEER]).pp_ups(TACKLE, 3).pp(TACKLE, 0),
    )?;
    b.ai_move_rolls([0, 1]);
    decision(&mut b, LEER)
}

#[test]
fn a_wild_member_with_no_usable_move_uses_struggle() -> Result<()> {
    let mut b = Battle::wild(player(), mon(RATTATA, [TACKLE]).pp(TACKLE, 0))?;
    decision(&mut b, STRUGGLE)
}

fn disabled(wild: bool) -> Result<()> {
    let builder = Battle::builder(
        mon(MEW, [DISABLE, SPLASH]),
        mon(RATTATA, [TACKLE, TAIL_WHIP]),
    );
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    b.turn(SPLASH, TACKLE)?;
    b.turn(DISABLE, TAIL_WHIP)?;
    assert_eq!(b.opponent().disabled_move, Some(TACKLE));
    b.ai_move_rolls([0, 1]);
    decision(&mut b, TAIL_WHIP)
}
#[test]
fn a_trainer_retries_the_disabled_move_slot() -> Result<()> {
    disabled(false)
}
#[test]
fn a_wild_member_retries_the_disabled_move_slot() -> Result<()> {
    disabled(true)
}
