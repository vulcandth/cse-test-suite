//! The neutral-hit helper follows pc-test-suite. It takes power and category
//! from the test, never from the game's move data.
use crate::support::{
    prelude::*,
    sides::{battle, play},
};

pub(crate) enum Power {
    Physical(u32),
    Special(u32),
}
pub(crate) use Power::{Physical, Special};

// Use a nonmatching attacker and a neutral target. A Normal target is
// unsuitable for Fighting and Ghost. A Water user would boost Water moves.
pub(crate) fn neutral(attack: Move, kind: Type, response: Move) -> Result<Battle> {
    let attacker = if kind == types::WATER {
        TYPHLOSION
    } else {
        FERALIGATR
    };
    let target = if matches!(kind, types::FIGHTING | types::GHOST) {
        VAPOREON
    } else {
        SNORLAX
    };
    Battle::new(mon(attacker, [attack]), mon(target, [response]))
}

fn strike(b: &mut Battle, attack: Move, response: Move) -> Result<Turn> {
    if matches!(
        attack,
        FLY | DIG | RAZOR_WIND | SKULL_BASH | SKY_ATTACK | SOLARBEAM | DIVE | BOUNCE
    ) {
        let t = b.turn(attack, SPLASH)?;
        assert_eq!(t.hits.len(), 0, "unexpected hit on the charging turn");
        return b.turn(Continue, response);
    }
    b.turn(attack, response)
}

pub(crate) fn check_power(attack: Move, kind: Type, category: Power, roll: u8) -> Result<()> {
    let mut b = neutral(attack, kind, SPLASH)?;
    let user = b.player();
    let foe = b.opponent();
    let (power, offense, defense) = match category {
        Physical(p) => (p, user.attack, foe.defense),
        Special(p) => (p, user.sp_attack, foe.sp_defense),
    };
    let factor = 2 * u32::from(user.level) / 5 + 2;
    let base = factor * power * u32::from(offense) / u32::from(defense) / 50 + 2;
    let expected = match (crate::GEN, roll) {
        (_, 15) => base,
        (2, 0) => base * 217 / 255,
        (3, 0) => base * 85 / 100,
        _ => unreachable!(),
    };
    assert!(expected < u32::from(foe.hp));
    if matches!(
        attack,
        FLY | DIG | RAZOR_WIND | SKULL_BASH | SKY_ATTACK | SOLARBEAM | DIVE | BOUNCE
    ) {
        let t = b.turn(attack, SPLASH)?;
        assert_eq!(t.hits.len(), 0, "unexpected hit on the charging turn");
    }
    let action = if b.player().charging() {
        Continue
    } else {
        attack.into()
    };
    const CORE_MIN: u8 = 217u8.rotate_left(1);
    if roll == 0 && crate::GEN == 3 {
        // Zero selects 85% on Gen3. Older builds reject it and draw again.
        b.damage_roll(Player, 0)
            .optional_roll_for("BattleCommand_DamageVariation.loop", CORE_MIN);
    } else {
        b.damage_roll(Player, if roll == 0 { CORE_MIN } else { 255 });
    }
    let t = b.turn(action, SPLASH)?;
    let hit = t
        .hits_by(Player)
        .next()
        .expect("the neutral attack must connect");
    assert_eq!(hit.movement, attack);
    assert!(!hit.critical);
    assert_eq!(u32::from(hit.damage()), expected);
    Ok(())
}

pub(crate) fn protected(attack: Move, kind: Type) -> Result<()> {
    let mut b = if matches!(
        attack,
        FLY | DIG | RAZOR_WIND | SKULL_BASH | SKY_ATTACK | SOLARBEAM | DIVE | BOUNCE
    ) {
        let attacker = if kind == types::WATER {
            TYPHLOSION
        } else {
            FERALIGATR
        };
        Battle::new(mon(attacker, [attack]), mon(SNORLAX, [SPLASH, PROTECT]))?
    } else {
        neutral(attack, kind, PROTECT)?
    };
    let t = strike(&mut b, attack, PROTECT)?;
    assert_eq!(t.first, Opponent);
    assert!(t.after_first.opponent.protected());
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    assert_eq!(t.hits_by(Player).count(), 0);
    Ok(())
}

pub(crate) fn check_critical(side: Side, attack: Move, roll: u8, critical: bool) -> Result<()> {
    let mut b = battle(side, mon(FERALIGATR, [attack]), mon(SNORLAX, [SPLASH]))?;
    let t = play(b.critical_roll(side, roll), side, attack, SPLASH)?;
    let hit = t
        .hits_by(side)
        .next()
        .expect("the critical check needs a hit");
    assert_eq!(hit.critical, critical);
    Ok(())
}
