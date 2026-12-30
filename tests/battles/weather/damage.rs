use super::*;

fn exposure(
    side: Side,
    setup: Move,
    kind: Species,
    action: Move,
    level: u8,
    immune: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(kind, [action]).level(level),
        mon(SNORLAX, [setup]),
    )?;
    let t = play(&mut b, side, action, setup)?;
    let before = t.before_residual.active(side);
    let after = t.after.active(side);
    assert_eq!(t.after.weather, condition(setup));
    assert_eq!(t.after.weather_turns, 4);
    if matches!(action, FLY | DIG | DIVE) {
        assert!(before.charging());
    }
    if level == 1 {
        assert!(before.max_hp < 16);
    }
    let lost = if immune {
        0
    } else {
        tick(setup, before.max_hp)
    };
    assert_eq!(before.hp - after.hp, lost);
    // Opposing party HP is written on recall, unlike the player copy.
    if side == Player {
        assert_eq!(b.party(side, 1)?.hp, after.hp);
    }
    Ok(())
}
both_sides!(
    sand_against_ground,
    exposure(SANDSTORM, SANDSHREW, SPLASH, 50, true)
);
both_sides!(
    sand_against_rock,
    exposure(SANDSTORM, SUDOWOODO, SPLASH, 50, true)
);
both_sides!(
    sand_against_steel_as_a_second_type,
    exposure(SANDSTORM, MAGNETON, SPLASH, 50, true)
);
both_sides!(
    sand_against_ice_as_a_second_type,
    exposure(SANDSTORM, LAPRAS, SPLASH, 50, false)
);
both_sides!(
    sand_against_ice_as_a_first_type,
    exposure(SANDSTORM, JYNX, SPLASH, 50, false)
);
both_sides!(
    sand_against_normal,
    exposure(SANDSTORM, EEVEE, SPLASH, 50, false)
);
both_sides!(
    sand_minimum_damage_is_one,
    exposure(SANDSTORM, MAGIKARP, SPLASH, 1, false)
);
both_sides!(
    sand_while_underground,
    exposure(SANDSTORM, EEVEE, DIG, 50, true)
);
both_sides!(
    sand_while_flying,
    exposure(SANDSTORM, EEVEE, FLY, 50, false)
);
both_sides!(
    sand_through_protect,
    exposure(SANDSTORM, EEVEE, PROTECT, 50, false)
);
both_sides!(
    sand_behind_a_substitute,
    exposure(SANDSTORM, EEVEE, SUBSTITUTE, 50, false)
);
both_sides!(
    sand_through_endure,
    exposure(SANDSTORM, EEVEE, ENDURE, 50, false)
);

gen3_only! {
    both_sides!(
        hail_against_ground,
        exposure(HAIL, SANDSHREW, SPLASH, 50, false)
    );
    both_sides!(
        hail_against_rock,
        exposure(HAIL, SUDOWOODO, SPLASH, 50, false)
    );
    both_sides!(
        hail_against_steel_as_a_second_type,
        exposure(HAIL, MAGNETON, SPLASH, 50, false)
    );
    both_sides!(
        hail_against_ice_as_a_second_type,
        exposure(HAIL, LAPRAS, SPLASH, 50, true)
    );
    both_sides!(
        hail_against_ice_as_a_first_type,
        exposure(HAIL, JYNX, SPLASH, 50, true)
    );
    both_sides!(
        hail_against_normal,
        exposure(HAIL, EEVEE, SPLASH, 50, false)
    );
    both_sides!(
        hail_minimum_damage_is_one,
        exposure(HAIL, MAGIKARP, SPLASH, 1, false)
    );
    both_sides!(hail_while_underground, exposure(HAIL, EEVEE, DIG, 50, true));
    both_sides!(hail_while_flying, exposure(HAIL, EEVEE, FLY, 50, false));
    both_sides!(
        hail_through_protect,
        exposure(HAIL, EEVEE, PROTECT, 50, false)
    );
    both_sides!(
        hail_behind_a_substitute,
        exposure(HAIL, EEVEE, SUBSTITUTE, 50, false)
    );
    both_sides!(
        hail_through_endure,
        exposure(HAIL, EEVEE, ENDURE, 50, false)
    );
    both_sides!(
        sand_while_diving,
        exposure(SANDSTORM, EEVEE, DIVE, 50, true),
        ignore_gen3 = "Dive takes storm damage underwater. See docs/regressions.md."
    );
    both_sides!(
        hail_while_diving,
        exposure(HAIL, EEVEE, DIVE, 50, true),
        ignore_gen3 = "Dive takes storm damage underwater. See docs/regressions.md."
    );
}
