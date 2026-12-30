use super::*;

fn sting(
    side: Side,
    species: Species,
    level: u8,
    setup: Move,
    roll: u8,
    expected: Status,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, TWINEEDLE]).level(level),
        mon(species, [SUBSTITUTE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(
        b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", roll),
        side,
        TWINEEDLE,
        SPLASH,
    )?;
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.hits[0].hit_substitute, setup == SUBSTITUTE);
    assert_eq!(t.hits[1].hit_substitute, setup == SUBSTITUTE && level < 100);
    assert_eq!(t.after.active(side.other()).status, expected);
    Ok(())
}
both_sides!(
    twineedle_poisons_normal,
    sting(SNORLAX, 50, SPLASH, 0, Status::Poison)
);
both_sides!(
    twineedle_can_fail_to_poison,
    sting(SNORLAX, 50, SPLASH, 255, Status::Healthy)
);
both_sides!(
    twineedle_cannot_poison_poison,
    sting(MUK, 50, SPLASH, 0, Status::Healthy)
);
both_sides!(
    twineedle_poisons_steel_only_on_core,
    sting(
        STEELIX,
        50,
        SPLASH,
        0,
        if crate::GEN == 2 {
            Status::Poison
        } else {
            Status::Healthy
        }
    ),
    ignore_gen3 = "Twineedle still poisons Steel types. See docs/regressions.md."
);
both_sides!(
    twineedle_cannot_poison_through_a_substitute,
    sting(SNORLAX, 50, SUBSTITUTE, 0, Status::Healthy)
);
both_sides!(
    twineedle_after_a_broken_substitute,
    sting(
        SNORLAX,
        100,
        SUBSTITUTE,
        0,
        if crate::GEN == 2 {
            Status::Healthy
        } else {
            Status::Poison
        }
    ),
    ignore_gen3 =
        "An initial substitute blocks poisoning on the second strike. See docs/regressions.md."
);
both_sides!(
    twineedle_without_a_substitute,
    sting(SNORLAX, 100, SPLASH, 0, Status::Poison)
);
