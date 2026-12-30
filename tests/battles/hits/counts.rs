use super::*;

fn count(side: Side, movement: Move, hits: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(AIPOM, [movement]).level(25),
        mon(SNORLAX, [SPLASH]),
    )?;
    if !matches!(movement, DOUBLE_KICK | BONEMERANG | TWINEEDLE) {
        select_count(&mut b, hits);
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    verify(&t, side, movement, hits);
    let perfect = matches!(
        movement,
        DOUBLE_KICK | TWINEEDLE | SPIKE_CANNON | ARM_THRUST | BULLET_SEED | ICICLE_SPEAR
    );
    assert_eq!(t.accuracy_checks.len(), usize::from(!perfect));
    Ok(())
}

fn miss(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(AIPOM, [movement]).level(25),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(b.accuracy_roll(side, 255), side, movement, SPLASH)?;
    assert_eq!(t.accuracy_checks.len(), 1);
    assert!(!t.messages.contains("HitTimesText"));
    verify(&t, side, movement, 0);
    Ok(())
}

both_sides!(double_kick_hits_twice, count(DOUBLE_KICK, 2));
both_sides!(twineedle_hits_twice, count(TWINEEDLE, 2));
both_sides!(bonemerang_hits_twice, count(BONEMERANG, 2));
both_sides!(bonemerang_misses_both_hits, miss(BONEMERANG));
both_sides!(doubleslap_hits_2_times, count(DOUBLESLAP, 2));
both_sides!(doubleslap_hits_3_times, count(DOUBLESLAP, 3));
both_sides!(doubleslap_hits_4_times, count(DOUBLESLAP, 4));
both_sides!(doubleslap_hits_5_times, count(DOUBLESLAP, 5));
both_sides!(doubleslap_misses_all_hits, miss(DOUBLESLAP));
both_sides!(comet_punch_hits_2_times, count(COMET_PUNCH, 2));
both_sides!(comet_punch_hits_3_times, count(COMET_PUNCH, 3));
both_sides!(comet_punch_hits_4_times, count(COMET_PUNCH, 4));
both_sides!(comet_punch_hits_5_times, count(COMET_PUNCH, 5));
both_sides!(comet_punch_misses_all_hits, miss(COMET_PUNCH));
both_sides!(fury_attack_hits_2_times, count(FURY_ATTACK, 2));
both_sides!(fury_attack_hits_3_times, count(FURY_ATTACK, 3));
both_sides!(fury_attack_hits_4_times, count(FURY_ATTACK, 4));
both_sides!(fury_attack_hits_5_times, count(FURY_ATTACK, 5));
both_sides!(fury_attack_misses_all_hits, miss(FURY_ATTACK));
both_sides!(pin_missile_hits_2_times, count(PIN_MISSILE, 2));
both_sides!(pin_missile_hits_3_times, count(PIN_MISSILE, 3));
both_sides!(pin_missile_hits_4_times, count(PIN_MISSILE, 4));
both_sides!(pin_missile_hits_5_times, count(PIN_MISSILE, 5));
both_sides!(pin_missile_misses_all_hits, miss(PIN_MISSILE));
both_sides!(spike_cannon_hits_2_times, count(SPIKE_CANNON, 2));
both_sides!(spike_cannon_hits_3_times, count(SPIKE_CANNON, 3));
both_sides!(spike_cannon_hits_4_times, count(SPIKE_CANNON, 4));
both_sides!(spike_cannon_hits_5_times, count(SPIKE_CANNON, 5));
both_sides!(barrage_hits_2_times, count(BARRAGE, 2));
both_sides!(barrage_hits_3_times, count(BARRAGE, 3));
both_sides!(barrage_hits_4_times, count(BARRAGE, 4));
both_sides!(barrage_hits_5_times, count(BARRAGE, 5));
both_sides!(barrage_misses_all_hits, miss(BARRAGE));
both_sides!(fury_swipes_hits_2_times, count(FURY_SWIPES, 2));
both_sides!(fury_swipes_hits_3_times, count(FURY_SWIPES, 3));
both_sides!(fury_swipes_hits_4_times, count(FURY_SWIPES, 4));
both_sides!(fury_swipes_hits_5_times, count(FURY_SWIPES, 5));
both_sides!(fury_swipes_misses_all_hits, miss(FURY_SWIPES));
both_sides!(bone_rush_hits_2_times, count(BONE_RUSH, 2));
both_sides!(bone_rush_hits_3_times, count(BONE_RUSH, 3));
both_sides!(bone_rush_hits_4_times, count(BONE_RUSH, 4));
both_sides!(bone_rush_hits_5_times, count(BONE_RUSH, 5));
both_sides!(bone_rush_misses_all_hits, miss(BONE_RUSH));
gen3_only! {
    both_sides!(arm_thrust_hits_2_times, count(ARM_THRUST, 2));
    both_sides!(arm_thrust_hits_3_times, count(ARM_THRUST, 3));
    both_sides!(arm_thrust_hits_4_times, count(ARM_THRUST, 4));
    both_sides!(arm_thrust_hits_5_times, count(ARM_THRUST, 5));
    both_sides!(bullet_seed_hits_2_times, count(BULLET_SEED, 2));
    both_sides!(bullet_seed_hits_3_times, count(BULLET_SEED, 3));
    both_sides!(bullet_seed_hits_4_times, count(BULLET_SEED, 4));
    both_sides!(bullet_seed_hits_5_times, count(BULLET_SEED, 5));
    both_sides!(icicle_spear_hits_2_times, count(ICICLE_SPEAR, 2));
    both_sides!(icicle_spear_hits_3_times, count(ICICLE_SPEAR, 3));
    both_sides!(icicle_spear_hits_4_times, count(ICICLE_SPEAR, 4));
    both_sides!(icicle_spear_hits_5_times, count(ICICLE_SPEAR, 5));
    both_sides!(rock_blast_hits_2_times, count(ROCK_BLAST, 2));
    both_sides!(rock_blast_hits_3_times, count(ROCK_BLAST, 3));
    both_sides!(rock_blast_hits_4_times, count(ROCK_BLAST, 4));
    both_sides!(rock_blast_hits_5_times, count(ROCK_BLAST, 5));
    both_sides!(rock_blast_misses_all_hits, miss(ROCK_BLAST));
}

// All 16 pairs of two-bit samples, including unused second samples,
// map to counts 2, 3, 4 and 5 in proportions 6:6:2:2.
fn distribution(side: Side, high: u8) -> Result<()> {
    let mut counts = [0; 4];
    for a in 0..4 {
        for b in 0..4 {
            let mut game = battle(
                side,
                mon(MEW, [FURY_SWIPES]).level(30),
                mon(SNORLAX, [SPLASH]),
            )?;
            let t = play(
                game.roll_for(COUNT, high | a)
                    .optional_roll_for(COUNT, high | b),
                side,
                FURY_SWIPES,
                SPLASH,
            )?;
            let n = t.hits.len();
            assert!((2..=5).contains(&n));
            counts[n - 2] += 1;
            let draws = t.random_checks.iter().filter(|x| x.caller == COUNT).count();
            assert_eq!(draws, if a < 2 { 1 } else { 2 });
        }
    }
    assert_eq!(counts, [6, 6, 2, 2]);
    Ok(())
}
both_sides!(hit_distribution_with_low_bits, distribution(0));
both_sides!(hit_distribution_with_high_bits, distribution(252));
