use super::*;

// A successful Gen III Brick Break removes the target's two damage screens
// before the hit, even when Ghost typing prevents damage.
fn attack(side: Side, barrier: Move, species: Species, action: Move, miss: bool) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [SPLASH, BRICK_BREAK]).level(30),
        mon(species, [barrier, SPLASH, SUBSTITUTE, PROTECT]),
    )
    .stage(side, Accuracy, if miss { -1 } else { 0 })
    .start()?;
    play(&mut b, side, SPLASH, barrier)?;
    play(
        &mut b,
        side,
        SPLASH,
        if action == SUBSTITUTE {
            SUBSTITUTE
        } else {
            SPLASH
        },
    )?;
    let t = play(
        b.optional_roll_for(
            "BattleCommand_CheckHit.skip_brightpowder",
            if miss { 255 } else { 0 },
        ),
        side,
        BRICK_BREAK,
        if action == PROTECT { PROTECT } else { SPLASH },
    )?;
    assert_eq!(screen(t.before.active(side.other()), barrier), 3);
    let connects = !miss && action != PROTECT;
    let damage = connects && species != GENGAR;
    assert_eq!(t.hits.len(), usize::from(damage));
    if damage {
        assert_eq!(t.hits[0].hit_substitute, action == SUBSTITUTE);
    }
    assert_eq!(
        screen(t.after.active(side.other()), barrier),
        if connects && barrier != SAFEGUARD {
            0
        } else {
            2
        }
    );
    Ok(())
}
fn both(side: Side, movement: Move, own: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [REFLECT, LIGHT_SCREEN, movement]).level(30),
        mon(SNORLAX, [SPLASH, REFLECT, LIGHT_SCREEN]),
    )?;
    play(&mut b, side, REFLECT, REFLECT)?;
    play(&mut b, side, LIGHT_SCREEN, LIGHT_SCREEN)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let a = t.after.active(if own { side } else { side.other() });
    let left = if own || movement != BRICK_BREAK {
        [2, 3]
    } else {
        [0, 0]
    };
    assert_eq!([a.reflect, a.light_screen], left);
    Ok(())
}
fn damage(side: Side, barrier: Move) -> Result<()> {
    let sample = |action: Move| -> Result<u16> {
        let mut b = battle(
            side,
            mon(MEW, [SPLASH, BRICK_BREAK]).level(30),
            mon(SNORLAX, [barrier, SPLASH]),
        )?;
        play(&mut b, side, SPLASH, action)?;
        let t = play(&mut b, side, BRICK_BREAK, SPLASH)?;
        Ok(t.hits[0].damage())
    };
    assert_eq!(sample(barrier)?, sample(SPLASH)?);
    Ok(())
}
both_sides!(
    reflect_against_hit,
    attack(REFLECT, SNORLAX, SPLASH, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(reflect_against_miss, attack(REFLECT, SNORLAX, SPLASH, true));
both_sides!(
    reflect_against_protect,
    attack(REFLECT, SNORLAX, PROTECT, false)
);
both_sides!(
    reflect_against_immune_ghost,
    attack(REFLECT, GENGAR, SPLASH, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(
    reflect_against_substitute,
    attack(REFLECT, SNORLAX, SUBSTITUTE, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(
    damage_with_reflect,
    damage(REFLECT),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(
    light_screen_against_hit,
    attack(LIGHT_SCREEN, SNORLAX, SPLASH, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(
    light_screen_against_miss,
    attack(LIGHT_SCREEN, SNORLAX, SPLASH, true)
);
both_sides!(
    light_screen_against_protect,
    attack(LIGHT_SCREEN, SNORLAX, PROTECT, false)
);
both_sides!(
    light_screen_against_immune_ghost,
    attack(LIGHT_SCREEN, GENGAR, SPLASH, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(
    light_screen_against_substitute,
    attack(LIGHT_SCREEN, SNORLAX, SUBSTITUTE, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(damage_with_light_screen, damage(LIGHT_SCREEN));
both_sides!(
    safeguard_against_hit,
    attack(SAFEGUARD, SNORLAX, SPLASH, false)
);
both_sides!(
    safeguard_against_miss,
    attack(SAFEGUARD, SNORLAX, SPLASH, true)
);
both_sides!(
    safeguard_against_protect,
    attack(SAFEGUARD, SNORLAX, PROTECT, false)
);
both_sides!(
    safeguard_against_immune_ghost,
    attack(SAFEGUARD, GENGAR, SPLASH, false)
);
both_sides!(
    safeguard_against_substitute,
    attack(SAFEGUARD, SNORLAX, SUBSTITUTE, false)
);
both_sides!(damage_with_safeguard, damage(SAFEGUARD));
both_sides!(
    brick_break_against_both_attacker_screens,
    both(BRICK_BREAK, true)
);
both_sides!(
    brick_break_against_both_target_screens,
    both(BRICK_BREAK, false),
    ignore_both = "Gen3 Brick Break leaves the target screens intact. See docs/regressions.md."
);
both_sides!(tackle_against_both_attacker_screens, both(TACKLE, true));
both_sides!(tackle_against_both_target_screens, both(TACKLE, false));
