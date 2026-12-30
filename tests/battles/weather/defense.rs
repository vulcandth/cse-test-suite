use super::*;

// Neither generation grants a Rock special-defense bonus in sand. Hail
// likewise grants no defense bonus. Compare direct hits before residual HP.
fn sample(side: Side, target: Species, setup: Move, attack: Move, crit: bool) -> Result<u16> {
    let mut b = battle(side, mon(MEW, [setup, attack]), mon(target, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(
        b.critical_roll(side, if crit { 0 } else { 255 }),
        side,
        attack,
        SPLASH,
    )?;
    assert_eq!(t.before.weather, condition(setup));
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.critical, crit);
    assert!(hit.damage() > 0 && hit.hp_after > 0);
    Ok(hit.damage())
}
fn defense(side: Side, target: Species, setup: Move, attack: Move, crit: bool) -> Result<()> {
    let clear = sample(side, target, SPLASH, attack, crit)?;
    assert_eq!(sample(side, target, setup, attack, crit)?, clear);
    Ok(())
}
both_sides!(
    physical_against_sudowoodo_in_sand,
    defense(SUDOWOODO, SANDSTORM, SWIFT, false)
);
both_sides!(
    critical_physical_against_sudowoodo_in_sand,
    defense(SUDOWOODO, SANDSTORM, SWIFT, true)
);
both_sides!(
    special_against_sudowoodo_in_sand,
    defense(SUDOWOODO, SANDSTORM, DRAGONBREATH, false)
);
both_sides!(
    critical_special_against_sudowoodo_in_sand,
    defense(SUDOWOODO, SANDSTORM, DRAGONBREATH, true)
);
both_sides!(
    physical_against_lapras_in_sand,
    defense(LAPRAS, SANDSTORM, SWIFT, false)
);
both_sides!(
    critical_physical_against_lapras_in_sand,
    defense(LAPRAS, SANDSTORM, SWIFT, true)
);
both_sides!(
    special_against_lapras_in_sand,
    defense(LAPRAS, SANDSTORM, DRAGONBREATH, false)
);
both_sides!(
    critical_special_against_lapras_in_sand,
    defense(LAPRAS, SANDSTORM, DRAGONBREATH, true)
);
both_sides!(
    physical_against_eevee_in_sand,
    defense(EEVEE, SANDSTORM, SWIFT, false)
);
both_sides!(
    critical_physical_against_eevee_in_sand,
    defense(EEVEE, SANDSTORM, SWIFT, true)
);
both_sides!(
    special_against_eevee_in_sand,
    defense(EEVEE, SANDSTORM, DRAGONBREATH, false)
);
both_sides!(
    critical_special_against_eevee_in_sand,
    defense(EEVEE, SANDSTORM, DRAGONBREATH, true)
);
gen3_only! {
    both_sides!(
        physical_against_sudowoodo_in_hail,
        defense(SUDOWOODO, HAIL, SWIFT, false)
    );
    both_sides!(
        critical_physical_against_sudowoodo_in_hail,
        defense(SUDOWOODO, HAIL, SWIFT, true)
    );
    both_sides!(
        special_against_sudowoodo_in_hail,
        defense(SUDOWOODO, HAIL, DRAGONBREATH, false)
    );
    both_sides!(
        critical_special_against_sudowoodo_in_hail,
        defense(SUDOWOODO, HAIL, DRAGONBREATH, true)
    );
    both_sides!(
        physical_against_lapras_in_hail,
        defense(LAPRAS, HAIL, SWIFT, false)
    );
    both_sides!(
        critical_physical_against_lapras_in_hail,
        defense(LAPRAS, HAIL, SWIFT, true)
    );
    both_sides!(
        special_against_lapras_in_hail,
        defense(LAPRAS, HAIL, DRAGONBREATH, false)
    );
    both_sides!(
        critical_special_against_lapras_in_hail,
        defense(LAPRAS, HAIL, DRAGONBREATH, true)
    );
    both_sides!(
        physical_against_eevee_in_hail,
        defense(EEVEE, HAIL, SWIFT, false)
    );
    both_sides!(
        critical_physical_against_eevee_in_hail,
        defense(EEVEE, HAIL, SWIFT, true)
    );
    both_sides!(
        special_against_eevee_in_hail,
        defense(EEVEE, HAIL, DRAGONBREATH, false)
    );
    both_sides!(
        critical_special_against_eevee_in_hail,
        defense(EEVEE, HAIL, DRAGONBREATH, true)
    );
}
