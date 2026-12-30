use super::*;

// The side under test is slower in every comparison. The priority
// fields are the actual return values from GetMovePriority.
fn compare(side: Side, slow: (Move, i8), fast: (Move, i8)) -> Result<()> {
    let mut b = battle(side, mon(SNORLAX, [slow.0]), mon(JOLTEON, [fast.0]))?;
    assert!(b.state().active(side).speed < b.state().active(side.other()).speed);
    let t = play(&mut b, side, slow.0, fast.0)?;
    let order = t.order.expect("missing priority comparison");
    assert_eq!(order.priority(side), slow.1);
    assert_eq!(order.priority(side.other()), fast.1);
    assert_eq!(t.first, if slow.1 > fast.1 { side } else { side.other() });
    Ok(())
}

const GUARD: i8 = if crate::GEN == 2 { 2 } else { 3 };
const REFLECTED: i8 = if crate::GEN == 2 { -1 } else { -5 };
const FORCE: i8 = if crate::GEN == 2 { -1 } else { -6 };
both_sides!(
    slower_endure_against_extremespeed,
    compare((ENDURE, GUARD), (EXTREMESPEED, 1))
);
both_sides!(
    slower_detect_against_quick_attack,
    compare((DETECT, GUARD), (QUICK_ATTACK, 1))
);
both_sides!(
    slower_protect_against_mach_punch,
    compare((PROTECT, GUARD), (MACH_PUNCH, 1))
);
both_sides!(
    slower_protect_against_detect,
    compare((PROTECT, GUARD), (DETECT, GUARD))
);
both_sides!(
    slower_endure_against_protect,
    compare((ENDURE, GUARD), (PROTECT, GUARD))
);
both_sides!(
    slower_quick_attack_against_endure,
    compare((QUICK_ATTACK, 1), (ENDURE, GUARD))
);
both_sides!(
    slower_quick_attack_against_splash,
    compare((QUICK_ATTACK, 1), (SPLASH, 0))
);
both_sides!(
    slower_mach_punch_against_splash,
    compare((MACH_PUNCH, 1), (SPLASH, 0))
);
both_sides!(
    slower_extremespeed_against_tackle,
    compare((EXTREMESPEED, 1), (TACKLE, 0))
);
both_sides!(
    slower_mach_punch_against_quick_attack,
    compare((MACH_PUNCH, 1), (QUICK_ATTACK, 1))
);
both_sides!(
    slower_extremespeed_against_mach_punch,
    compare((EXTREMESPEED, 1), (MACH_PUNCH, 1))
);
both_sides!(
    slower_quick_attack_against_extremespeed,
    compare((QUICK_ATTACK, 1), (EXTREMESPEED, 1))
);
both_sides!(
    slower_tackle_against_splash,
    compare((TACKLE, 0), (SPLASH, 0))
);
both_sides!(
    slower_splash_against_quick_attack,
    compare((SPLASH, 0), (QUICK_ATTACK, 1))
);
both_sides!(
    slower_splash_against_vital_throw,
    compare((SPLASH, 0), (VITAL_THROW, -1))
);
both_sides!(
    slower_splash_against_counter,
    compare((SPLASH, 0), (COUNTER, REFLECTED))
);
both_sides!(
    slower_splash_against_mirror_coat,
    compare((SPLASH, 0), (MIRROR_COAT, REFLECTED))
);
both_sides!(
    slower_splash_against_roar,
    compare((SPLASH, 0), (ROAR, FORCE))
);
both_sides!(
    slower_splash_against_whirlwind,
    compare((SPLASH, 0), (WHIRLWIND, FORCE))
);
both_sides!(
    slower_counter_against_mirror_coat,
    compare((COUNTER, REFLECTED), (MIRROR_COAT, REFLECTED))
);
both_sides!(
    slower_vital_throw_against_counter,
    compare((VITAL_THROW, -1), (COUNTER, REFLECTED))
);
both_sides!(
    slower_vital_throw_against_mirror_coat,
    compare((VITAL_THROW, -1), (MIRROR_COAT, REFLECTED))
);
both_sides!(
    slower_vital_throw_against_whirlwind,
    compare((VITAL_THROW, -1), (WHIRLWIND, FORCE))
);
both_sides!(
    slower_counter_against_roar,
    compare((COUNTER, REFLECTED), (ROAR, FORCE))
);
both_sides!(
    slower_mirror_coat_against_whirlwind,
    compare((MIRROR_COAT, REFLECTED), (WHIRLWIND, FORCE))
);
both_sides!(
    slower_whirlwind_against_roar,
    compare((WHIRLWIND, FORCE), (ROAR, FORCE))
);

gen3_only! {
    both_sides!(
        slower_fake_out_against_splash,
        compare((FAKE_OUT, 1), (SPLASH, 0)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_snatch_against_protect,
        compare((SNATCH, 4), (PROTECT, GUARD)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_magic_coat_against_endure,
        compare((MAGIC_COAT, 4), (ENDURE, GUARD)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_tackle_against_focus_punch,
        compare((TACKLE, 0), (FOCUS_PUNCH, -3)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_vital_throw_against_focus_punch,
        compare((VITAL_THROW, -1), (FOCUS_PUNCH, -3)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_splash_against_revenge,
        compare((SPLASH, 0), (REVENGE, -4)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
    both_sides!(
        slower_revenge_against_counter,
        compare((REVENGE, -4), (COUNTER, REFLECTED)),
        ignore_both = "Gen3 priority differs from its generation table. See docs/regressions.md."
    );
}

// These controls change only one selected move from the Gen3 cases.
gen3_only! {
    both_sides!(
        slower_protect_against_protect,
        compare((PROTECT, GUARD), (PROTECT, GUARD))
    );
    both_sides!(
        slower_endure_against_endure,
        compare((ENDURE, GUARD), (ENDURE, GUARD))
    );
    both_sides!(
        slower_tackle_against_counter,
        compare((TACKLE, 0), (COUNTER, REFLECTED))
    );
    both_sides!(
        slower_counter_against_counter,
        compare((COUNTER, REFLECTED), (COUNTER, REFLECTED))
    );
}
