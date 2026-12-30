use super::*;

const RELEASE: &str = "UserWasReleasedFromStringBuffer1";
const HURT: &str = "UsersHurtByStringBuffer1";

fn duration(side: Side, attack: Move, roll: u8, turns: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH]),
        mon(SNORLAX, [attack, SPLASH]).level(20),
    )?;
    if attack == SAND_TOMB {
        b.optional_roll_for("BattleCommand_TrapTarget.got_trap", roll);
    } else {
        b.roll_for("BattleCommand_TrapTarget.got_trap", roll);
    }
    for n in 1..=turns + 2 {
        let t = play(&mut b, side, SPLASH, if n == 1 { attack } else { SPLASH })?;
        if n == 1 {
            assert_eq!(t.hits[0].movement, attack);
        }
        let before = t.before_residual.active(side);
        let after = t.after.active(side);
        let loss = if n <= turns { before.max_hp / 16 } else { 0 };
        assert_eq!(before.hp - after.hp, loss, "{attack:?} turn {n}");
        assert_eq!(after.wrap_turns, (turns + 1).saturating_sub(n));
        assert_eq!(t.messages.contains(HURT), n <= turns);
        assert_eq!(t.messages.contains(RELEASE), n == turns + 1);
    }
    Ok(())
}
both_sides!(wrap_has_2_damage_turns_before_release, duration(WRAP, 0, 2));
both_sides!(wrap_has_3_damage_turns_before_release, duration(WRAP, 1, 3));
both_sides!(wrap_has_4_damage_turns_before_release, duration(WRAP, 2, 4));
both_sides!(wrap_has_5_damage_turns_before_release, duration(WRAP, 3, 5));
both_sides!(bind_has_2_damage_turns_before_release, duration(BIND, 0, 2));
both_sides!(bind_has_3_damage_turns_before_release, duration(BIND, 1, 3));
both_sides!(bind_has_4_damage_turns_before_release, duration(BIND, 2, 4));
both_sides!(bind_has_5_damage_turns_before_release, duration(BIND, 3, 5));
both_sides!(
    clamp_has_2_damage_turns_before_release,
    duration(CLAMP, 0, 2)
);
both_sides!(
    clamp_has_3_damage_turns_before_release,
    duration(CLAMP, 1, 3)
);
both_sides!(
    clamp_has_4_damage_turns_before_release,
    duration(CLAMP, 2, 4)
);
both_sides!(
    clamp_has_5_damage_turns_before_release,
    duration(CLAMP, 3, 5)
);
both_sides!(
    whirlpool_has_2_damage_turns_before_release,
    duration(WHIRLPOOL, 0, 2)
);
both_sides!(
    whirlpool_has_3_damage_turns_before_release,
    duration(WHIRLPOOL, 1, 3)
);
both_sides!(
    whirlpool_has_4_damage_turns_before_release,
    duration(WHIRLPOOL, 2, 4)
);
both_sides!(
    whirlpool_has_5_damage_turns_before_release,
    duration(WHIRLPOOL, 3, 5)
);
both_sides!(
    fire_spin_has_2_damage_turns_before_release,
    duration(FIRE_SPIN, 0, 2)
);
both_sides!(
    fire_spin_has_3_damage_turns_before_release,
    duration(FIRE_SPIN, 1, 3)
);
both_sides!(
    fire_spin_has_4_damage_turns_before_release,
    duration(FIRE_SPIN, 2, 4)
);
both_sides!(
    fire_spin_has_5_damage_turns_before_release,
    duration(FIRE_SPIN, 3, 5)
);

gen3_only! {
    both_sides!(
        sand_tomb_shortest_duration,
        duration(SAND_TOMB, 0, 2),
        ignore_gen3 = "Sand Tomb has no binding effect. See docs/regressions.md."
    );
    both_sides!(
        sand_tomb_longest_duration,
        duration(SAND_TOMB, 3, 5),
        ignore_gen3 = "Sand Tomb has no binding effect. See docs/regressions.md."
    );
}
