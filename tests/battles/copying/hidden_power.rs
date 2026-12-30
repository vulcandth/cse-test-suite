use super::*;

fn genes(p: Mon, high: bool) -> Mon {
    if crate::GEN == 2 {
        p.dvs([if high { 15 } else { 0 }; 6])
    } else {
        p.ivs([if high { 31 } else { 0 }; 6])
    }
}

// In these two generations Hidden Power reads the active genetic values.
// Switch to an identical neutral defender before measuring either hit.
fn check(side: Side, own: bool, other: bool, choice: Move) -> Result<()> {
    let user = genes(mon(MEW, [TRANSFORM, SPLASH, HIDDEN_POWER]), own);
    let model = genes(mon(EEVEE, [HIDDEN_POWER, SPLASH]), other);
    let mut b = battle(side, user, [model, mon(QUILAVA, [SPLASH])])?;
    let first = play(&mut b, side, choice, SPLASH)?;
    let copied = choice == TRANSFORM;
    assert_eq!(first.after.active(side).transformed(), copied);
    let t = play(
        b.critical_roll(side, 255).damage_roll(side, 255),
        side,
        HIDDEN_POWER,
        switch(2),
    )?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    let a = t.before.active(side);
    let d = t.after_first.active(side.other());
    assert_eq!(d.species, QUILAVA);
    let high = if copied { other } else { own };
    let (ty, power, attack, defense) = if high {
        (types::DARK, 70, a.sp_attack, d.sp_defense)
    } else {
        (
            types::FIGHTING,
            if crate::GEN == 2 { 31 } else { 30 },
            a.attack,
            d.defense,
        )
    };
    assert_eq!(h.move_type, ty);
    assert_eq!(
        u32::from(h.damage()),
        22 * power * u32::from(attack) / u32::from(defense) / 50 + 2
    );
    Ok(())
}

both_sides!(transform_dark_into_dark, check(true, true, TRANSFORM));
both_sides!(transform_dark_into_fighting, check(true, false, TRANSFORM));
both_sides!(transform_fighting_into_dark, check(false, true, TRANSFORM));
both_sides!(
    transform_fighting_into_fighting,
    check(false, false, TRANSFORM)
);
both_sides!(splash_dark_into_dark, check(true, true, SPLASH));
both_sides!(splash_dark_into_fighting, check(true, false, SPLASH));
both_sides!(splash_fighting_into_dark, check(false, true, SPLASH));
both_sides!(splash_fighting_into_fighting, check(false, false, SPLASH));
