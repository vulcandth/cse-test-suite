use super::*;

fn text(side: Side, target: Species, repeat: bool, expected: &str) -> Result<()> {
    let mut b = battle(side, mon(MACHOP, [LEECH_SEED]), mon(target, [SPLASH]))?;
    if repeat {
        let first = play(&mut b, side, LEECH_SEED, SPLASH)?;
        assert!(first.after.active(side.other()).seeded());
    }
    let t = play(&mut b, side, LEECH_SEED, SPLASH)?;
    t.messages.assert_has(expected);
    for other in ["DoesntAffectText", "WasSeededText", "EvadedText"] {
        if other != expected {
            t.messages.assert_absent(other);
        }
    }
    assert_eq!(t.after.active(side.other()).seeded(), target != ODDISH);
    Ok(())
}

both_sides!(
    grass_target_has_the_immunity_message,
    text(ODDISH, false, "DoesntAffectText")
);
both_sides!(
    a_first_seed_announces_success,
    text(SNORLAX, false, "WasSeededText")
);
both_sides!(
    a_second_seed_reports_evasion,
    text(SNORLAX, true, "EvadedText")
);
