//! docs/sources.md#screens. Compare pre-random damage with only the screen changed.
use super::{battle, both_sides, builder, play, screen};
use crate::PROFILE;
use crate::support::prelude::*;
use cse_test_suite::{Emulator, SIDES};

fn check(movement: u16, matching: u8, other: u8) -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(movement)?;
        let mut damage = |screen| -> Result<u16> {
            b.set(&side.other().var("Screens"), screen)?;
            b.call("BattleCommand_DamageStats")?;
            b.call("BattleCommand_DamageCalc")?;
            b.word("wCurDamage")
        };
        let plain = damage(0)?;
        let protected = damage(matching)?;
        assert!(
            protected > 0 && protected < plain,
            "{side:?} unprotected={plain}, protected={protected}"
        );
        assert_eq!(damage(other)?, plain);
        assert_eq!(damage(other | matching)?, protected);
    }
    Ok(())
}

#[test]
fn reflect_command_against_tackle() -> Result<()> {
    check(0x21, 16, 8)
}
#[test]
fn light_screen_command_against_water_gun() -> Result<()> {
    check(0x37, 8, 16)
}

// No STAB, type multiplier, stat overflow or random reduction in this pair.
// Halving the base before adding 2 is equivalent to doubling Defense here.
fn sample(
    side: Side,
    barrier: Move,
    attack: Move,
    setup: Move,
    critical: bool,
    stage: i8,
) -> Result<u16> {
    let stat = if barrier == REFLECT { Attack } else { SpAttack };
    let mut b = builder(
        side,
        mon(KANGASKHAN, [barrier, SPLASH]),
        mon(CROBAT, [attack, SPLASH]).level(40),
    )
    .stage(side.other(), stat, stage)
    .start()?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(
        b.critical_roll(side.other(), if critical { 0 } else { 255 }),
        side,
        SPLASH,
        attack,
    )?;
    let h = t.hits[0];
    assert_eq!(h.target, side);
    assert_eq!(h.critical, critical);
    assert!(h.hp_after > 0 && h.damage() > 0);
    assert_eq!(
        screen(t.after.active(side), barrier),
        if setup == barrier { 3 } else { 0 }
    );
    Ok(h.damage())
}

fn reduction(side: Side, barrier: Move, attack: Move, reduced: bool) -> Result<()> {
    let full = sample(side, barrier, attack, SPLASH, false, 0)?;
    let actual = sample(side, barrier, attack, barrier, false, 0)?;
    let expected = if reduced { (full - 2) / 2 + 2 } else { full };
    assert_eq!(actual, expected);
    Ok(())
}
fn critical(side: Side, barrier: Move, attack: Move, stage: i8) -> Result<()> {
    let full = sample(side, barrier, attack, SPLASH, true, stage)?;
    let actual = sample(side, barrier, attack, barrier, true, stage)?;
    if crate::GEN == 2 && stage > 0 {
        assert!(actual < full);
    } else {
        assert_eq!(actual, full);
    }
    Ok(())
}

fn fixed(side: Side, barrier: Move, attack: Move, damage: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(KANGASKHAN, [SPLASH, barrier]),
        mon(CROBAT, [SPLASH, attack]).level(40),
    )?;
    play(&mut b, side, barrier, SPLASH)?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(screen(t.before.active(side), barrier), 4);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), damage);
    Ok(())
}
both_sides!(reflect_reduces_tackle, reduction(REFLECT, TACKLE, true));
both_sides!(
    reflect_reduces_rock_throw,
    reduction(REFLECT, ROCK_THROW, true)
);
both_sides!(reflect_reduces_swift, reduction(REFLECT, SWIFT, true));
both_sides!(
    reflect_leaves_full_damage_from_water_gun,
    reduction(REFLECT, WATER_GUN, false)
);
both_sides!(
    reflect_leaves_full_damage_from_bite,
    reduction(REFLECT, BITE, false)
);
both_sides!(
    reflect_leaves_full_damage_from_fire_punch,
    reduction(REFLECT, FIRE_PUNCH, false)
);
both_sides!(
    reflect_leaves_full_damage_from_ice_punch,
    reduction(REFLECT, ICE_PUNCH, false)
);
both_sides!(
    reflect_leaves_full_damage_from_thunderpunch,
    reduction(REFLECT, THUNDERPUNCH, false)
);
both_sides!(
    reflect_does_not_reduce_seismic_toss,
    fixed(REFLECT, SEISMIC_TOSS, 40)
);
both_sides!(
    reflect_does_not_reduce_sonicboom,
    fixed(REFLECT, SONICBOOM, 20)
);
both_sides!(
    reflect_does_not_reduce_dragon_rage,
    fixed(REFLECT, DRAGON_RAGE, 40)
);
both_sides!(
    reflect_critical_with_lowered_offense,
    critical(REFLECT, TACKLE, -2)
);
both_sides!(
    reflect_critical_with_neutral_offense,
    critical(REFLECT, TACKLE, 0)
);
both_sides!(
    reflect_critical_with_raised_offense,
    critical(REFLECT, TACKLE, 2),
    ignore_gen3 =
        "Gen3 still applies the screen to a boosted critical hit. See docs/regressions.md."
);
both_sides!(
    light_screen_leaves_full_damage_from_tackle,
    reduction(LIGHT_SCREEN, TACKLE, false)
);
both_sides!(
    light_screen_leaves_full_damage_from_rock_throw,
    reduction(LIGHT_SCREEN, ROCK_THROW, false)
);
both_sides!(
    light_screen_leaves_full_damage_from_swift,
    reduction(LIGHT_SCREEN, SWIFT, false)
);
both_sides!(
    light_screen_reduces_water_gun,
    reduction(LIGHT_SCREEN, WATER_GUN, true)
);
both_sides!(
    light_screen_reduces_bite,
    reduction(LIGHT_SCREEN, BITE, true)
);
both_sides!(
    light_screen_reduces_fire_punch,
    reduction(LIGHT_SCREEN, FIRE_PUNCH, true)
);
both_sides!(
    light_screen_reduces_ice_punch,
    reduction(LIGHT_SCREEN, ICE_PUNCH, true)
);
both_sides!(
    light_screen_reduces_thunderpunch,
    reduction(LIGHT_SCREEN, THUNDERPUNCH, true)
);
both_sides!(
    light_screen_does_not_reduce_seismic_toss,
    fixed(LIGHT_SCREEN, SEISMIC_TOSS, 40)
);
both_sides!(
    light_screen_does_not_reduce_sonicboom,
    fixed(LIGHT_SCREEN, SONICBOOM, 20)
);
both_sides!(
    light_screen_does_not_reduce_dragon_rage,
    fixed(LIGHT_SCREEN, DRAGON_RAGE, 40)
);
both_sides!(
    light_screen_critical_with_lowered_offense,
    critical(LIGHT_SCREEN, WATER_GUN, -2)
);
both_sides!(
    light_screen_critical_with_neutral_offense,
    critical(LIGHT_SCREEN, WATER_GUN, 0)
);
both_sides!(
    light_screen_critical_with_raised_offense,
    critical(LIGHT_SCREEN, WATER_GUN, 2),
    ignore_gen3 =
        "Gen3 still applies the screen to a boosted critical hit. See docs/regressions.md."
);
