use super::*;

// Read the IDs before Sketch, Mimic or Mirror Move can consume them.
// Both records must refer to the actual move slot, even during charge.
fn action(side: Side, choice: Move, charged: bool) -> Result<()> {
    let mut b = battle(side, mon(JOLTEON, [choice]), mon(SMEARGLE, [SPLASH]))?;
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).charging(), charged);
    assert_eq!(
        t.after.active(side).pp(choice) + 1,
        t.before.active(side).pp(choice)
    );
    let e = b.emulator();
    let id = e.byte(&side.mon("Moves"))?;
    assert_ne!(id, 0);
    let who = if side == Player { "Player" } else { "Enemy" };
    let last = e.byte(&format!("wLast{who}Move"))?;
    let counter = e.byte(&format!("wLast{who}CounterMove"))?;
    assert_eq!([last, counter], [id; 2]);
    Ok(())
}
both_sides!(growl_on_the_first_turn, action(GROWL, false));
both_sides!(defense_curl_on_the_first_turn, action(DEFENSE_CURL, false));
both_sides!(pound_on_the_first_turn, action(POUND, false));
both_sides!(fly_on_the_first_turn, action(FLY, true));
both_sides!(dig_on_the_first_turn, action(DIG, true));
both_sides!(
    sky_attack_on_the_first_turn,
    action(SKY_ATTACK, true),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    skull_bash_on_the_first_turn,
    action(SKULL_BASH, true),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    razor_wind_on_the_first_turn,
    action(RAZOR_WIND, true),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    solarbeam_on_the_first_turn,
    action(SOLARBEAM, true),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);

gen3_only! {
    both_sides!(
        dive_on_the_first_turn,
        action(DIVE, true),
        ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
    );
    both_sides!(water_pulse_on_the_first_turn, action(WATER_PULSE, false));
}

// Compare the same charge after the user made a substitute. Only the
// preparation turn changes, keeping move IDs in identical slots.
fn behind_substitute(side: Side, setup: Move, movement: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [movement, SUBSTITUTE, SPLASH]),
        mon(SMEARGLE, [SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.before.active(side).substitute_hp > 0, setup == SUBSTITUTE);
    assert!(t.after.active(side).charging());
    let e = b.emulator();
    let id = e.byte(&side.mon("Moves"))?;
    let who = if side == Player { "Player" } else { "Enemy" };
    assert_eq!(
        [
            e.byte(&format!("wLast{who}Move"))?,
            e.byte(&format!("wLast{who}CounterMove"))?
        ],
        [id; 2]
    );
    Ok(())
}
both_sides!(
    solarbeam_after_substitute,
    behind_substitute(SUBSTITUTE, SOLARBEAM),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    solarbeam_after_splash,
    behind_substitute(SPLASH, SOLARBEAM),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    sky_attack_after_substitute,
    behind_substitute(SUBSTITUTE, SKY_ATTACK),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(
    sky_attack_after_splash,
    behind_substitute(SPLASH, SKY_ATTACK),
    ignore_gen3 = "Charging writes the high byte of a RAM address into both history fields. See docs/regressions.md."
);
both_sides!(fly_after_substitute, behind_substitute(SUBSTITUTE, FLY));
both_sides!(fly_after_splash, behind_substitute(SPLASH, FLY));
both_sides!(dig_after_substitute, behind_substitute(SUBSTITUTE, DIG));
both_sides!(dig_after_splash, behind_substitute(SPLASH, DIG));
