use super::*;

fn reuse(side: Side, first: Move, second: Move, reply: Move, returns: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply, SPLASH]),
        mon(MEW, [first, second]),
    )?;
    let start = play(&mut b, side, SPLASH, first)?;
    assert_eq!(start.hits.len(), 1);
    let t = play(&mut b, side, reply, second)?;
    if second == SPLASH {
        check(&t, side, reply, 0);
    } else {
        response(&t, side, second, reply, returns);
    }
    Ok(())
}

fn accuracy(side: Side, first: Move, second: Move, reply: Move, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply, SPLASH]),
        mon(MEW, [first, second]),
    )?;
    let start = play(&mut b, side, SPLASH, first)?;
    assert_eq!(start.hits.len(), 1);
    let t = play(b.accuracy_roll(side.other(), roll), side, reply, second)?;
    if roll == 255 {
        assert!(t.hits.is_empty());
        check(&t, side, reply, 0);
    } else {
        assert_ne!(start.hits[0].damage(), t.hits[0].damage());
        response(&t, side, second, reply, true);
    }
    Ok(())
}

fn poison(side: Side, attack: Move, reply: Move, returns: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply]).status(Status::Poison),
        mon(MEW, [attack]),
    )?;
    let t = play(&mut b, side, reply, attack)?;
    let direct = t.hits_by(side.other()).map(|h| h.damage()).sum::<u16>();
    assert_eq!(direct > 0, returns);
    assert!(t.before.active(side).hp - t.after.active(side).hp > direct);
    check(&t, side, reply, 2 * direct);
    Ok(())
}
both_sides!(
    counter_cannot_reuse_after_splash,
    reuse(SEISMIC_TOSS, SPLASH, COUNTER, false)
);
both_sides!(
    counter_cannot_reuse_after_category_change,
    reuse(SEISMIC_TOSS, DRAGON_RAGE, COUNTER, false)
);
both_sides!(
    counter_uses_new_category,
    reuse(DRAGON_RAGE, SEISMIC_TOSS, COUNTER, true)
);
both_sides!(
    counter_cannot_reuse_after_miss,
    accuracy(SEISMIC_TOSS, TACKLE, COUNTER, 255)
);
both_sides!(
    counter_uses_new_damage,
    accuracy(SEISMIC_TOSS, TACKLE, COUNTER, 0)
);
both_sides!(counter_ignores_poison_alone, poison(SPLASH, COUNTER, false));
both_sides!(
    counter_excludes_poison_from_reply,
    poison(SEISMIC_TOSS, COUNTER, true)
);
both_sides!(
    mirror_coat_cannot_reuse_after_splash,
    reuse(DRAGON_RAGE, SPLASH, MIRROR_COAT, false)
);
both_sides!(
    mirror_coat_cannot_reuse_after_category_change,
    reuse(DRAGON_RAGE, SEISMIC_TOSS, MIRROR_COAT, false)
);
both_sides!(
    mirror_coat_uses_new_category,
    reuse(SEISMIC_TOSS, DRAGON_RAGE, MIRROR_COAT, true)
);
both_sides!(
    mirror_coat_cannot_reuse_after_miss,
    accuracy(DRAGON_RAGE, HYDRO_PUMP, MIRROR_COAT, 255)
);
both_sides!(
    mirror_coat_uses_new_damage,
    accuracy(DRAGON_RAGE, HYDRO_PUMP, MIRROR_COAT, 0)
);
both_sides!(
    mirror_coat_ignores_poison_alone,
    poison(SPLASH, MIRROR_COAT, false)
);
both_sides!(
    mirror_coat_excludes_poison_from_reply,
    poison(DRAGON_RAGE, MIRROR_COAT, true)
);
