use super::*;
use std::cmp::Ordering;

fn residual(side: Side, condition: Status, denominator: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH]).status(condition),
        mon(SNORLAX, [SPLASH]),
    )?;
    for turn in 1..=4 {
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        let before = t.before.active(side);
        let unit = (before.max_hp / denominator).max(1);
        let multiplier = if condition == Toxic { turn } else { 1 };
        assert_eq!(before.hp - t.after.active(side).hp, unit * multiplier);
    }
    Ok(())
}
both_sides!(poison_removes_an_eighth_each_turn, residual(Poison, 8));
both_sides!(burn_removes_an_eighth_each_turn, residual(Burn, 8));
both_sides!(toxic_adds_a_sixteenth_each_turn, residual(Toxic, 16));

fn burn(attack: Move, expected: Ordering) -> Result<()> {
    crate::support::Damage::new(mon(MEW, [attack]), mon(SNORLAX, [SPLASH]), attack)
        .compare(Player, Burn, Healthy, expected)
}

#[test]
fn burn_reduces_physical_damage() -> Result<()> {
    burn(TACKLE, Ordering::Less)
}

#[test]
fn burn_leaves_special_damage_unchanged() -> Result<()> {
    burn(WATER_GUN, Ordering::Equal)
}

// In Core the faster combatant has already taken its residual
// damage by the time the slower attack lands.
fn timing(side: Side, status: Status, divisor: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH]).status(status),
        mon(SNORLAX, [TACKLE]),
    )?;
    let t = play(&mut b, side, SPLASH, TACKLE)?;
    assert_eq!(t.first, side);
    let max = t.before.active(side).max_hp;
    let loss = max / divisor;
    assert_eq!(
        t.hits[0].hp_before,
        if crate::GEN == 2 { max - loss } else { max }
    );
    assert_eq!(t.after.active(side).hp, max - loss - t.hits[0].damage());
    Ok(())
}
both_sides!(
    burn_and_a_slower_attack,
    timing(Burn, 8),
    ignore_gen3 = "Status damage precedes the slower action on Gen3. See docs/regressions.md."
);
both_sides!(
    poison_and_a_slower_attack,
    timing(Poison, 8),
    ignore_gen3 = "Status damage precedes the slower action on Gen3. See docs/regressions.md."
);
both_sides!(
    toxic_and_a_slower_attack,
    timing(Toxic, 16),
    ignore_gen3 = "Status damage precedes the slower action on Gen3. See docs/regressions.md."
);
both_sides!(
    healthy_target_and_a_slower_attack,
    timing(Healthy, u16::MAX)
);
