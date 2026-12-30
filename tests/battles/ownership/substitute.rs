use super::*;

fn transfer(side: Side, movement: Move, level: u8, user: Move, target: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, SUBSTITUTE, movement]).level(level),
        mon(EEVEE, [SPLASH, SUBSTITUTE]).item(METAL_COAT),
    )?;
    play(&mut b, side, user, target)?;
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    let covered = target == SUBSTITUTE;
    assert_eq!(hit.hit_substitute, covered);
    if covered {
        assert!(hit.substitute_damage() > 0);
        assert_eq!(hit.substitute_after == 0, level == 100);
        assert_eq!(hit.damage(), 0);
    } else {
        assert!(hit.damage() > 0);
    }
    let take = !covered && can_take(side);
    held(&b, side, if take { METAL_COAT } else { NO_ITEM })?;
    held(&b, side.other(), if take { NO_ITEM } else { METAL_COAT })
}

both_sides!(
    thief_hits_an_intact_substitute,
    transfer(THIEF, 25, SPLASH, SUBSTITUTE)
);
both_sides!(
    thief_breaks_a_substitute,
    transfer(THIEF, 100, SPLASH, SUBSTITUTE)
);
both_sides!(
    thief_hits_directly_at_level_25,
    transfer(THIEF, 25, SPLASH, SPLASH),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_hits_directly_at_level_100,
    transfer(THIEF, 100, SPLASH, SPLASH),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_can_steal_behind_its_own_substitute,
    transfer(THIEF, 25, SUBSTITUTE, SPLASH),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);

gen3_only! {
    both_sides!(
        covet_hits_an_intact_substitute,
        transfer(COVET, 25, SPLASH, SUBSTITUTE)
    );
    both_sides!(
        covet_breaks_a_substitute,
        transfer(COVET, 100, SPLASH, SUBSTITUTE)
    );
    both_sides!(
        covet_hits_directly_at_level_25,
        transfer(COVET, 25, SPLASH, SPLASH),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_hits_directly_at_level_100,
        transfer(COVET, 100, SPLASH, SPLASH),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_can_steal_behind_its_own_substitute,
        transfer(COVET, 25, SUBSTITUTE, SPLASH),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
}
