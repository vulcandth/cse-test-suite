use super::*;

fn sap(side: Side, user: u16, target: u16, after: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [LEECH_SEED]).hp(user),
        mon(EEVEE, [SPLASH]).hp(target),
    )?;
    let t = play(&mut b, side, LEECH_SEED, SPLASH)?;
    assert_eq!(t.first, side);
    assert!(t.hits.is_empty());
    assert_eq!(t.before.active(side.other()).max_hp, 130);
    assert_eq!(t.after.active(side.other()).hp, target.saturating_sub(16));
    assert_eq!(t.after.active(side).hp, after);
    Ok(())
}
both_sides!(recovery_from_1_hp, sap(50, 1, 51));
both_sides!(recovery_from_2_hp, sap(50, 2, 52));
both_sides!(recovery_from_8_hp, sap(50, 8, 58));
both_sides!(recovery_from_15_hp, sap(50, 15, 65));
both_sides!(recovery_from_16_hp, sap(50, 16, 66));
both_sides!(recovery_from_17_hp, sap(50, 17, 66));
both_sides!(recovery_from_130_hp, sap(50, 130, 66));

both_sides!(healing_stops_at_max_hp, sap(174, 130, 175));
both_sides!(healing_at_exact_limit, sap(159, 130, 175));
both_sides!(a_full_user_stays_at_full_hp, sap(175, 130, 175));

fn barrier(side: Side, species: Species, setup: Move, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [LEECH_SEED, SPLASH]).hp(40),
        mon(species, [setup, SPLASH]),
    )?;
    let t = play(&mut b, side, LEECH_SEED, setup)?;
    assert_eq!(t.after.active(side.other()).seeded(), hit);
    let next = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(
        next.after.active(side).hp > next.before.active(side).hp,
        hit
    );
    Ok(())
}
both_sides!(grass_blocks_seed, barrier(MEGANIUM, GROWL, false));
both_sides!(water_allows_seed, barrier(FERALIGATR, GROWL, true));
both_sides!(protect_blocks_seed, barrier(FERALIGATR, PROTECT, false));
both_sides!(
    substitute_blocks_seed,
    barrier(FERALIGATR, SUBSTITUTE, false)
);
both_sides!(endure_allows_seed, barrier(FERALIGATR, ENDURE, true));

fn recipient(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [LEECH_SEED, SPLASH]).hp(50),
            mon(LAPRAS, [SPLASH]).hp(10),
        ],
        mon(EEVEE, [SPLASH]),
    )?;
    let start = play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(
        t.after.active(side).hp,
        if setup == LEECH_SEED { 26 } else { 10 }
    );
    assert_eq!(b.party(side, 1)?.hp, start.after.active(side).hp);
    Ok(())
}
both_sides!(replacement_receives_the_next_drain, recipient(LEECH_SEED));
both_sides!(replacement_without_a_seed, recipient(SPLASH));
