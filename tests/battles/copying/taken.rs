//! Mirror Move remembers the last eligible move received by this battler.
use super::*;

fn taken(b: &Battle, side: Side) -> Result<Move> {
    let label = if side == Player {
        "wPlayerLastTakenMove"
    } else {
        "wEnemyLastTakenMove"
    };
    match b.emulator().byte(label)? {
        0 => Ok(NO_MOVE),
        id => b.emulator().move_from_id(id),
    }
}

// Pound and Heat Wave share the low byte of their permanent move index.
fn replace(side: Side, first: Move, second: Move) -> Result<()> {
    let user = mon(SNORLAX, [SPLASH, MIRROR_MOVE]);
    let mut b = battle(side, user, mon(JOLTEON, [first, second, SPLASH]))?;
    play(&mut b, side, SPLASH, first)?;
    assert_eq!(taken(&b, side)?, first);
    play(&mut b, side, SPLASH, second)?;
    assert_eq!(taken(&b, side)?, second);
    assert_eq!(taken(&b, side.other())?, NO_MOVE);
    let t = play(&mut b, side, MIRROR_MOVE, SPLASH)?;
    assert_eq!(t.hits_by(side).next().map(|h| h.movement), Some(second));
    Ok(())
}

both_sides!(heat_wave_replaces_pound, replace(POUND, HEAT_WAVE));
both_sides!(pound_replaces_heat_wave, replace(HEAT_WAVE, POUND));

fn charge(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SPLASH]),
        mon(JOLTEON, [POUND, movement]),
    )?;
    play(&mut b, side, SPLASH, POUND)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.after.active(side.other()).charging());
    assert_eq!(taken(&b, side)?, POUND);
    let t = play(&mut b, side, SPLASH, Continue)?;
    assert_eq!(
        t.hits_by(side.other()).next().map(|h| h.movement),
        Some(movement)
    );
    assert_eq!(taken(&b, side)?, movement);
    Ok(())
}
both_sides!(solarbeam_replaces_pound_only_on_release, charge(SOLARBEAM));
both_sides!(fly_replaces_pound_only_on_release, charge(FLY));

fn miss(side: Side, roll: u8, expected: Move) -> Result<()> {
    let mut b = battle(side, mon(SNORLAX, [SPLASH]), mon(JOLTEON, [POUND, TACKLE]))?;
    play(&mut b, side, SPLASH, POUND)?;
    b.accuracy_roll(side.other(), roll);
    let t = play(&mut b, side, SPLASH, TACKLE)?;
    assert_eq!(
        t.hits_by(side.other()).count(),
        usize::from(expected == TACKLE)
    );
    assert_eq!(taken(&b, side)?, expected);
    Ok(())
}
both_sides!(a_miss_keeps_the_previous_hit, miss(255, POUND));
both_sides!(a_hit_replaces_the_previous_hit, miss(0, TACKLE));

fn recall(side: Side, action: Action, expected: Move) -> Result<()> {
    let user = mon(SNORLAX, [SPLASH, BATON_PASS, MIRROR_MOVE]);
    let mut b = battle(side, [user.clone(), user], mon(JOLTEON, [POUND, SPLASH]))?;
    play(&mut b, side, SPLASH, POUND)?;
    assert_eq!(taken(&b, side)?, POUND);
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(
        t.after.active(side).slot,
        if expected == POUND { 1 } else { 2 }
    );
    assert_eq!(taken(&b, side)?, expected);
    let t = play(&mut b, side, MIRROR_MOVE, SPLASH)?;
    assert_eq!(
        t.hits_by(side).next().map(|h| h.movement),
        (expected != NO_MOVE).then_some(expected)
    );
    Ok(())
}
both_sides!(staying_keeps_the_hit, recall(SPLASH.into(), POUND));
both_sides!(the_replacement_has_taken_no_hit, recall(switch(2), NO_MOVE));
both_sides!(
    baton_pass_does_not_pass_a_hit,
    recall(BATON_PASS.into(), NO_MOVE)
);
