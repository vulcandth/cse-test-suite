//! Item fixtures shared by the individual items and their interaction tests.
use crate::support::{
    attacks::Power,
    prelude::*,
    sides::{battle, held, play},
};

/// Keep STAB and type effectiveness neutral. Only the held item changes.
pub(crate) fn item_power(
    side: Side,
    supply: Item,
    movement: Move,
    kind: Type,
    power: Power,
    boost: bool,
) -> Result<()> {
    let user = if kind == types::WATER {
        TYPHLOSION
    } else {
        FERALIGATR
    };
    let target = if matches!(kind, types::FIGHTING | types::GHOST) {
        VAPOREON
    } else {
        SNORLAX
    };
    let mut b = battle(
        side,
        mon(user, [movement]).item(supply),
        mon(target, [SPLASH]),
    )?;
    let u = b.state().active(side);
    let t = b.state().active(side.other());
    let (power, att, def) = match power {
        Power::Physical(p) => (p, u.attack, t.defense),
        Power::Special(p) => (p, u.sp_attack, t.sp_defense),
    };
    let mut offense = u32::from(att);
    if boost && crate::GEN == 3 {
        offense = offense * 11 / 10;
    }
    let mut base = (2 * u32::from(u.level) / 5 + 2) * power * offense / u32::from(def) / 50;
    if boost && crate::GEN == 2 {
        base = base * 11 / 10;
    }
    let turn = play(
        b.critical_roll(side, 255).damage_roll(side, 255),
        side,
        movement,
        SPLASH,
    )?;
    let hit = turn.hits_by(side).next().expect("a neutral hit");
    assert_eq!(hit.move_type, kind);
    assert!(!hit.critical && hit.hp_after > 0);
    held(&b, side, supply)?;
    assert_eq!(u32::from(hit.damage()), base + 2);
    Ok(())
}

pub(crate) fn critical_item(
    side: Side,
    species: Species,
    supply: Item,
    attack: Move,
    roll: u8,
    critical: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(species, [attack]).item(supply),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(b.critical_roll(side, roll), side, attack, SPLASH)?;
    held(&b, side, supply)?;
    let hit = t.hits_by(side).next().expect("attack must hit");
    assert_eq!(hit.critical, critical);
    Ok(())
}

/// A level 50 Eevee has 130 HP with the default DVs or IVs.
pub(crate) fn at_hp(side: Side, supply: Item, hp: u16, gain: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(hp).item(supply),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.state().active(side).max_hp, 130);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).hp, hp + gain);
    let after = if gain == 0 || supply == item::LEFTOVERS {
        supply
    } else {
        item::NO_ITEM
    };
    held(&b, side, after)
}

/// The holder acts before the slower attacker. A new status cannot
/// prevent the holder's move or expire on that turn.
pub(crate) fn inflict(side: Side, supply: Item, movement: Move) -> Result<Battle> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).item(supply),
        mon(MACHOP, [movement]).level(40),
    )?;
    if matches!(movement, ICE_BEAM | FIRE_PUNCH | POISON_STING) {
        b.effect_roll(side.other(), 0);
    }
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    Ok(b)
}
