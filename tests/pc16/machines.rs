//! The TM or HM item, its ordinal in the pocket and its taught move
//! are three distinct numbers. Exercise both conversion tables.
use super::{
    AF, BC, Emulator, GEN, Item, Move, Pokemon, Result, collect, machine, moves::*, species,
};
use cse_test_suite::Move as Attack;

fn check(number: u8, movement: Attack) -> Result<()> {
    let mut b = machine()?;
    let start = if GEN == 2 { 0x300 } else { 0x400 };
    let index = start + u16::from(number - 1);
    // Make the item ID differ from the pocket number and the low byte.
    Item.allocate(&mut b, 0x100, if number <= 12 { 14 } else { 10 })?;
    Move.allocate(&mut b, 1, 10)?;
    let cpu = b.call_with("GetNumberedTMHM", &[(BC, u16::from(number))])?;
    let id = cpu.c;
    assert_ne!(id, number);
    assert_ne!(id, number - 1);
    assert_eq!(Item.entry(&b, id)?, index);
    assert_eq!(
        b.call_with("GetTMHMNumber", &[(BC, u16::from(id))])?.c,
        number
    );

    b.set("wCurItem", id)?;
    b.set("wNamedObjectIndex", id)?;
    let hm = number > 50;
    let f = b.call_with("IsHM", &[(AF, u16::from(id) << 8)])?.f;
    assert_eq!(f & 0x10 != 0, hm);
    b.call("GetItemName")?;
    let label = if hm { number - 50 } else { number };
    let name = [
        if hm { 0x87 } else { 0x93 },
        0x8c,
        0xf6 + label / 10,
        0xf6 + label % 10,
        0x50,
    ];
    assert_eq!(b.read::<5>("wStringBuffer1")?, name);
    assert_eq!(b.byte("wNamedObjectIndex")?, id);

    b.call("GetTMHMItemMove")?;
    let attack_id = b.byte("wTempTMHM")?;
    assert_eq!(Move.entry(&b, attack_id)?, movement.id());
    assert_eq!(b.move_from_id(attack_id)?, movement);
    b.set("wPutativeTMHMMove", attack_id)?;
    // Move each selection beyond the recently allocated IDs.
    b.set("wNamedObjectIndex", 0)?;
    Item.allocate(&mut b, 0x200, Item.recent())?;
    Move.allocate(&mut b, 100, Move.recent() + 1)?;
    collect(&mut b)?;
    assert_eq!(Item.entry(&b, id)?, index);
    assert_eq!(Move.entry(&b, attack_id)?, movement.id());
    compatible(&mut b, species::MEW, true)?;
    compatible(&mut b, species::MAGIKARP, false)
}

fn compatible(b: &mut Emulator, species: cse_test_suite::Species, expected: bool) -> Result<()> {
    let id = Pokemon.id(b, species.id())?;
    b.set("wCurPartySpecies", id)?;
    assert_eq!(b.call("CanLearnTMHMMove")?.c != 0, expected, "{species:?}");
    Ok(())
}

macro_rules! machines {
    ($($name:ident: $number:literal, $core:ident, $gen3:ident);+ $(;)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            check($number, if GEN == 2 { $core } else { $gen3 })
        }
    )+};
}

// English Crystal and Generation III, in pocket order.
machines! {
    tm01: 1, DYNAMICPUNCH, FOCUS_PUNCH;
    tm02: 2, HEADBUTT, DRAGON_CLAW;
    tm03: 3, CURSE, WATER_PULSE;
    tm04: 4, ROLLOUT, CALM_MIND;
    tm05: 5, ROAR, ROAR;
    tm06: 6, TOXIC, TOXIC;
    tm07: 7, ZAP_CANNON, HAIL;
    tm08: 8, ROCK_SMASH, BULK_UP;
    tm09: 9, PSYCH_UP, BULLET_SEED;
    tm10: 10, HIDDEN_POWER, HIDDEN_POWER;
    tm11: 11, SUNNY_DAY, SUNNY_DAY;
    tm12: 12, SWEET_SCENT, TAUNT;
    tm13: 13, SNORE, ICE_BEAM;
    tm14: 14, BLIZZARD, BLIZZARD;
    tm15: 15, HYPER_BEAM, HYPER_BEAM;
    tm16: 16, ICY_WIND, LIGHT_SCREEN;
    tm17: 17, PROTECT, PROTECT;
    tm18: 18, RAIN_DANCE, RAIN_DANCE;
    tm19: 19, GIGA_DRAIN, GIGA_DRAIN;
    tm20: 20, ENDURE, SAFEGUARD;
    tm21: 21, FRUSTRATION, FRUSTRATION;
    tm22: 22, SOLARBEAM, SOLARBEAM;
    tm23: 23, IRON_TAIL, IRON_TAIL;
    tm24: 24, DRAGONBREATH, THUNDERBOLT;
    tm25: 25, THUNDER, THUNDER;
    tm26: 26, EARTHQUAKE, EARTHQUAKE;
    tm27: 27, RETURN, RETURN;
    tm28: 28, DIG, DIG;
    tm29: 29, PSYCHIC_M, PSYCHIC_M;
    tm30: 30, SHADOW_BALL, SHADOW_BALL;
    tm31: 31, MUD_SLAP, BRICK_BREAK;
    tm32: 32, DOUBLE_TEAM, DOUBLE_TEAM;
    tm33: 33, ICE_PUNCH, REFLECT;
    tm34: 34, SWAGGER, SHOCK_WAVE;
    tm35: 35, SLEEP_TALK, FLAMETHROWER;
    tm36: 36, SLUDGE_BOMB, SLUDGE_BOMB;
    tm37: 37, SANDSTORM, SANDSTORM;
    tm38: 38, FIRE_BLAST, FIRE_BLAST;
    tm39: 39, SWIFT, ROCK_TOMB;
    tm40: 40, DEFENSE_CURL, AERIAL_ACE;
    tm41: 41, THUNDERPUNCH, TORMENT;
    tm42: 42, DREAM_EATER, FACADE;
    tm43: 43, DETECT, SECRET_POWER;
    tm44: 44, REST, REST;
    tm45: 45, ATTRACT, ATTRACT;
    tm46: 46, THIEF, THIEF;
    tm47: 47, STEEL_WING, STEEL_WING;
    tm48: 48, FIRE_PUNCH, SKILL_SWAP;
    tm49: 49, FURY_CUTTER, SNATCH;
    tm50: 50, NIGHTMARE, OVERHEAT;
    hm01: 51, CUT, CUT;
    hm02: 52, FLY, FLY;
    hm03: 53, SURF, SURF;
    hm04: 54, STRENGTH, STRENGTH;
    hm05: 55, FLASH, FLASH;
    hm06: 56, WHIRLPOOL, ROCK_SMASH;
    hm07: 57, WATERFALL, WATERFALL;
}
gen3_only! {
    #[test]
    fn hm08() -> Result<()> {
        check(58, DIVE)
    }
}
