use super::*;

fn rock(side: Side, movement: Move, n: usize, first: u8, last: u8, flinch: bool) -> Result<()> {
    const ROCK: &str = "BattleCommand_HeldFlinch";
    let mut b = battle(
        side,
        mon(MEW, [movement]).level(35).item(item::KINGS_ROCK),
        mon(SNORLAX, [SWORDS_DANCE]),
    )?;
    if movement == FURY_SWIPES {
        select_count(&mut b, n);
    }
    b.optional_roll_for(ROCK, first);
    for _ in 2..n {
        b.optional_roll_for(ROCK, 255);
    }
    let t = play(
        b.optional_roll_for(ROCK, last),
        side,
        movement,
        SWORDS_DANCE,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), n);
    assert_eq!(
        t.after.active(side.other()).stage(Attack),
        if flinch { 0 } else { 2 }
    );
    Ok(())
}
both_sides!(double_kick_can_flinch, rock(DOUBLE_KICK, 2, 0, 255, true));
both_sides!(double_kick_no_flinch, rock(DOUBLE_KICK, 2, 255, 255, false));
both_sides!(
    double_kick_extra_chance_in_gen3,
    rock(DOUBLE_KICK, 2, 255, 0, crate::GEN == 3),
    ignore_gen3 = "King’s Rock is checked only once. See docs/regressions.md."
);
both_sides!(bonemerang_can_flinch, rock(BONEMERANG, 2, 0, 255, true));
both_sides!(bonemerang_no_flinch, rock(BONEMERANG, 2, 255, 255, false));
both_sides!(
    bonemerang_extra_chance_in_gen3,
    rock(BONEMERANG, 2, 255, 0, crate::GEN == 3),
    ignore_gen3 = "King’s Rock is checked only once. See docs/regressions.md."
);
both_sides!(fury_swipes_can_flinch, rock(FURY_SWIPES, 5, 0, 255, true));
both_sides!(fury_swipes_no_flinch, rock(FURY_SWIPES, 5, 255, 255, false));
both_sides!(
    fury_swipes_extra_chance_in_gen3,
    rock(FURY_SWIPES, 5, 255, 0, crate::GEN == 3),
    ignore_gen3 = "King’s Rock is checked only once. See docs/regressions.md."
);

both_sides!(
    twineedle_flinch_only_on_core,
    rock(TWINEEDLE, 2, 0, 0, crate::GEN == 2),
    ignore_gen3 = "Twineedle still allows King’s Rock. See docs/regressions.md."
);
both_sides!(twineedle_no_flinch, rock(TWINEEDLE, 2, 255, 255, false));
