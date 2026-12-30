use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn one_hit(side: Side) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [TACKLE, GROWL]), mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert_eq!(hit.user, side);
    assert_eq!(hit.movement, TACKLE);
    assert!(hit.damage() > 0);
    assert_eq!(hit.hp_after, t.after.active(side.other()).hp);
    assert_eq!(
        b.state().active(side).pp(TACKLE),
        t.before.active(side).pp(TACKLE) - 1
    );
    held(&b, side, item::NO_ITEM)?;
    let t2 = play(&mut b, side, GROWL, SPLASH)?;
    assert_eq!(t2.before, t.after);
    assert_eq!(t2.after.active(side.other()).stage(Attack), -1);
    assert_eq!(t2.number, 2);
    Ok(())
}

both_sides!(successive_turns_preserve_hp_pp_and_stages, one_hit());

#[test]
fn custom_level_reaches_the_active_battler() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [SPLASH]).level(23), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().level, 23);
    Ok(())
}

#[test]
fn hp_is_read_as_a_big_endian_word() -> Result<()> {
    let b = Battle::new(
        mon(SNORLAX, [SPLASH]).level(100).hp(321),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().hp, 321);
    Ok(())
}

#[test]
fn move_pp_comes_from_the_rom() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().pp(TACKLE), 35);
    Ok(())
}

#[test]
fn custom_starting_pp_is_preserved() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH, GROWL]).pp(GROWL, 7),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().pp(GROWL), 7);
    Ok(())
}

#[test]
fn speed_evs_change_move_order() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).evs([0, 0, 0, 252, 0, 0]),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

core_only! {
#[test]
fn attack_dv_changes_calculated_stat() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH]).dvs([7, 0, 15, 15, 15, 15]),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().attack < b.opponent().attack);
    Ok(())
}
}

gen3_only! {
#[test]
fn adamant_boosts_physical_attack() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH]).nature(nature::ADAMANT),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().attack > b.opponent().attack);
    Ok(())
}
#[test]
fn attack_iv_changes_calculated_stat() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH]).ivs([31, 0, 31, 31, 31, 31]),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().attack < b.opponent().attack);
    Ok(())
}
}
