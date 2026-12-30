use super::*;
use item::{LEFTOVERS, NO_ITEM};

fn weather(side: Side, setup: Move, hp: u16, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(hp).item(LEFTOVERS),
        mon(MEW, [setup]),
    )?;
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(t.after.active(side).hp, expected);
    assert_eq!(
        t.after.outcome,
        if expected == 0 {
            outcome(side)
        } else {
            Outcome::InProgress
        }
    );
    assert_eq!(t.messages.contains("RecoveredWithItem"), expected > 0);
    Ok(())
}
both_sides!(
    leftovers_restores_eight_in_clear_weather,
    weather(SPLASH, 20, 28)
);
both_sides!(
    sand_before_leftovers,
    weather(SANDSTORM, 20, if crate::GEN == 2 { 12 } else { 20 })
);
both_sides!(
    sand_can_faint_the_holder_before_recovery,
    weather(SANDSTORM, if crate::GEN == 2 { 16 } else { 8 }, 0)
);
gen3_only! {
    both_sides!(hail_before_leftovers, weather(HAIL, 20, 20));
    both_sides!(
        hail_can_faint_the_holder_before_recovery,
        weather(HAIL, 8, 0)
    );
}

fn seed(side: Side, roll: u8, item: Item, status: Status, left: u16, gain: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(16).status(status).item(item),
        mon(MEW, [LEECH_SEED]).hp(80),
    )?;
    let t = play(
        b.accuracy_roll(side.other(), roll),
        side,
        SPLASH,
        LEECH_SEED,
    )?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side.other()).hp - 80, gain);
    assert_eq!(t.after.active(side).hp, left);
    Ok(())
}
both_sides!(
    leftovers_and_leech_seed,
    seed(
        0,
        LEFTOVERS,
        Healthy,
        if crate::GEN == 2 { 0 } else { 8 },
        16
    ),
    ignore_gen3 = "Gen3 resolves Leech Seed and Curse before Leftovers. See docs/regressions.md."
);
both_sides!(
    leftovers_after_a_missed_seed,
    seed(255, LEFTOVERS, Healthy, 24, 0)
);
both_sides!(
    poison_and_leech_seed,
    seed(0, NO_ITEM, Poison, 0, if crate::GEN == 2 { 0 } else { 16 }),
    ignore_gen3 = "Gen3 resolves poison before Leech Seed. See docs/regressions.md."
);
both_sides!(poison_after_a_missed_seed, seed(255, NO_ITEM, Poison, 0, 0));
both_sides!(
    seed_without_poison_or_leftovers,
    seed(0, NO_ITEM, Healthy, 0, 16)
);

fn curse(side: Side, hp: u16, status: Status, item: Item, left: u16, tick: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(hp).status(status).item(item),
        mon(GENGAR, [CURSE]),
    )?;
    let t = play(&mut b, side, SPLASH, CURSE)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.messages.contains("HurtByCurse"), tick);
    if status == Burn && tick {
        t.messages.assert_order(&["HurtByBurn", "HurtByCurse"]);
    }
    assert_eq!(t.after.active(side).hp, left);
    Ok(())
}
both_sides!(burn_precedes_curse, curse(60, Burn, NO_ITEM, 12, true));
both_sides!(
    burn_knockout_prevents_curse,
    curse(16, Burn, NO_ITEM, 0, false)
);
both_sides!(
    leftovers_and_curse,
    curse(
        32,
        Healthy,
        LEFTOVERS,
        if crate::GEN == 2 { 0 } else { 8 },
        true
    ),
    ignore_gen3 = "Gen3 resolves Leech Seed and Curse before Leftovers. See docs/regressions.md."
);
both_sides!(
    curse_without_leftovers,
    curse(32, Healthy, NO_ITEM, 0, true)
);

fn trap(side: Side, roll: u8) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [SPLASH]), mon(GENGAR, [CURSE, WRAP]))?;
    play(&mut b, side, SPLASH, CURSE)?;
    let t = play(b.accuracy_roll(side.other(), roll), side, SPLASH, WRAP)?;
    let hit = roll == 0;
    if hit {
        t.messages
            .assert_order(&["HurtByCurse", "UsersHurtByStringBuffer1"]);
    }
    t.messages.assert_contains("HurtByCurse");
    assert_eq!(t.messages.contains("UsersHurtByStringBuffer1"), hit);
    assert_eq!(
        t.before.active(side).hp - t.after.active(side).hp,
        32 + t.hits.iter().map(Hit::damage).sum::<u16>() + if hit { 8 } else { 0 }
    );
    Ok(())
}
both_sides!(curse_precedes_wrap, trap(0));
both_sides!(curse_continues_when_wrap_misses, trap(255));

fn delayed(side: Side, setup: Move, item: Item, hp: u16, hit_hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [FUTURE_SIGHT, SPLASH]),
        mon(
            MEW,
            if setup == SPLASH {
                vec![SPLASH]
            } else {
                vec![setup, SPLASH]
            },
        )
        .hp(hp)
        .item(item),
    )?;
    play(&mut b, side, FUTURE_SIGHT, setup)?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.damage(), 37);
    assert_eq!(hit.hp_before, hit_hp);
    Ok(())
}
both_sides!(
    future_sight_in_clear_weather,
    delayed(SPLASH, NO_ITEM, 175, 175)
);
both_sides!(
    future_sight_and_sand,
    delayed(
        SANDSTORM,
        NO_ITEM,
        175,
        if crate::GEN == 2 { 133 } else { 145 }
    ),
    ignore_gen3 =
        "Gen3 resolves Future Sight before weather or Leftovers. See docs/regressions.md."
);
both_sides!(
    future_sight_and_leftovers,
    delayed(
        SPLASH,
        LEFTOVERS,
        100,
        if crate::GEN == 2 { 120 } else { 130 }
    ),
    ignore_gen3 =
        "Gen3 resolves Future Sight before weather or Leftovers. See docs/regressions.md."
);
both_sides!(
    future_sight_without_leftovers,
    delayed(SPLASH, NO_ITEM, 100, 100)
);
gen3_only! {
    both_sides!(
        future_sight_and_hail,
        delayed(HAIL, NO_ITEM, 175, 145),
        ignore_gen3 =
            "Gen3 resolves Future Sight before weather or Leftovers. See docs/regressions.md."
    );
}

fn faster(side: Side, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [SPLASH]).status(Poison).hp(hp),
        mon(SNORLAX, [SPLASH]).status(Burn).hp(1),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.first, side);
    let loser = if hp == 1 { side } else { side.other() };
    assert_eq!(t.after.outcome, outcome(loser));
    assert_eq!(t.after.active(loser).hp, 0);
    assert!(t.after.active(loser.other()).hp > 0);
    Ok(())
}
both_sides!(the_faster_poison_knockout_precedes_burn, faster(1));
both_sides!(burn_resolves_when_the_faster_member_survives, faster(80));

fn weather_status(side: Side, setup: Move, status: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(1).status(status),
        mon(MEW, [setup]),
    )?;
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(t.after.outcome, outcome(side));
    let text = match status {
        Burn => "HurtByBurn",
        Poison => "HurtByPoison",
        _ => unreachable!(),
    };
    let status_first = crate::GEN == 2 || setup == SPLASH;
    assert_eq!(t.messages.contains(text), status_first);
    assert_eq!(
        t.messages.contains("SandstormHits") || t.messages.contains("PeltedByHail"),
        !status_first
    );
    Ok(())
}
both_sides!(
    burn_and_sand_at_one_hp,
    weather_status(SANDSTORM, Burn),
    ignore_gen3 = "Gen3 applies status before storm damage. See docs/regressions.md."
);
both_sides!(
    poison_and_sand_at_one_hp,
    weather_status(SANDSTORM, Poison),
    ignore_gen3 = "Gen3 applies status before storm damage. See docs/regressions.md."
);
both_sides!(
    burn_in_clear_weather_at_one_hp,
    weather_status(SPLASH, Burn)
);
both_sides!(
    poison_in_clear_weather_at_one_hp,
    weather_status(SPLASH, Poison)
);
gen3_only! {
    both_sides!(
        burn_and_hail_at_one_hp,
        weather_status(HAIL, Burn),
        ignore_gen3 = "Gen3 applies status before storm damage. See docs/regressions.md."
    );
    both_sides!(
        poison_and_hail_at_one_hp,
        weather_status(HAIL, Poison),
        ignore_gen3 = "Gen3 applies status before storm damage. See docs/regressions.md."
    );
}
