use super::*;

fn damage(side: Side, status: Status, n: u8, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).status(status),
        mon(SNORLAX, [SPLASH]),
    )?;
    for _ in 1..n {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(t.before.active(side).hp - after.hp, hp);
    assert_eq!(after.toxic_count, if status == Toxic { n } else { 0 });
    Ok(())
}
both_sides!(ordinary_poison_on_turn_1, damage(Poison, 1, 16));
both_sides!(bad_poison_on_turn_1, damage(Toxic, 1, 8));
both_sides!(ordinary_poison_on_turn_2, damage(Poison, 2, 16));
both_sides!(bad_poison_on_turn_2, damage(Toxic, 2, 16));
both_sides!(ordinary_poison_on_turn_3, damage(Poison, 3, 16));
both_sides!(bad_poison_on_turn_3, damage(Toxic, 3, 24));
both_sides!(ordinary_poison_on_turn_4, damage(Poison, 4, 16));
both_sides!(bad_poison_on_turn_4, damage(Toxic, 4, 32));
both_sides!(ordinary_poison_on_turn_5, damage(Poison, 5, 16));
both_sides!(bad_poison_on_turn_5, damage(Toxic, 5, 40));

fn minimum(side: Side, status: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).level(1).status(status),
        mon(MEW, [SPLASH]),
    )?;
    for turn in 1..=3 {
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        assert_eq!(t.before.active(side).max_hp, 11);
        assert_eq!(
            t.before.active(side).hp - t.after.active(side).hp,
            if status == Toxic { turn } else { 1 }
        );
    }
    Ok(())
}
both_sides!(one_hp_minimum_for_burn, minimum(Burn));
both_sides!(one_hp_minimum_for_poison, minimum(Poison));
both_sides!(bad_poison_starts_at_one_hp, minimum(Toxic));
