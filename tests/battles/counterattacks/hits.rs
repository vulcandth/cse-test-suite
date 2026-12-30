use super::*;

fn multi(
    side: Side,
    attack: Move,
    reply: Move,
    n: usize,
    index: usize,
    returns: bool,
) -> Result<()> {
    let mut b = battle(side, mon(MEW, [reply]), mon(MEW, [attack]).level(35))?;
    if !matches!(attack, DOUBLE_KICK | TWINEEDLE | BONEMERANG) {
        crate::hits::select_count(&mut b, n);
    }
    for i in 0..n {
        b.critical_roll(side.other(), if index == i { 0 } else { 255 });
    }
    let t = play(&mut b, side, reply, attack)?;
    let hits = t.hits_by(side.other()).collect::<Vec<_>>();
    assert_eq!(hits.len(), n);
    assert!(hits[index].critical);
    let last = hits[n - 1].damage();
    assert_ne!(last, hits[0].damage());
    check(&t, side, reply, if returns { 2 * last } else { 0 });
    Ok(())
}
both_sides!(
    counter_double_kick_critical_1_of_2,
    multi(DOUBLE_KICK, COUNTER, 2, 0, true)
);
both_sides!(
    counter_double_kick_critical_2_of_2,
    multi(DOUBLE_KICK, COUNTER, 2, 1, true)
);
both_sides!(
    mirror_coat_double_kick_critical_1_of_2,
    multi(DOUBLE_KICK, MIRROR_COAT, 2, 0, false)
);
both_sides!(
    mirror_coat_double_kick_critical_2_of_2,
    multi(DOUBLE_KICK, MIRROR_COAT, 2, 1, false)
);
both_sides!(
    counter_twineedle_critical_1_of_2,
    multi(TWINEEDLE, COUNTER, 2, 0, true)
);
both_sides!(
    counter_twineedle_critical_2_of_2,
    multi(TWINEEDLE, COUNTER, 2, 1, true)
);
both_sides!(
    mirror_coat_twineedle_critical_1_of_2,
    multi(TWINEEDLE, MIRROR_COAT, 2, 0, false)
);
both_sides!(
    mirror_coat_twineedle_critical_2_of_2,
    multi(TWINEEDLE, MIRROR_COAT, 2, 1, false)
);
both_sides!(
    counter_bonemerang_critical_1_of_2,
    multi(BONEMERANG, COUNTER, 2, 0, true)
);
both_sides!(
    counter_bonemerang_critical_2_of_2,
    multi(BONEMERANG, COUNTER, 2, 1, true)
);
both_sides!(
    mirror_coat_bonemerang_critical_1_of_2,
    multi(BONEMERANG, MIRROR_COAT, 2, 0, false)
);
both_sides!(
    mirror_coat_bonemerang_critical_2_of_2,
    multi(BONEMERANG, MIRROR_COAT, 2, 1, false)
);
both_sides!(
    counter_fury_swipes_critical_1_of_2,
    multi(FURY_SWIPES, COUNTER, 2, 0, true)
);
both_sides!(
    counter_fury_swipes_critical_2_of_2,
    multi(FURY_SWIPES, COUNTER, 2, 1, true)
);
both_sides!(
    mirror_coat_fury_swipes_critical_1_of_2,
    multi(FURY_SWIPES, MIRROR_COAT, 2, 0, false)
);
both_sides!(
    mirror_coat_fury_swipes_critical_2_of_2,
    multi(FURY_SWIPES, MIRROR_COAT, 2, 1, false)
);
both_sides!(
    counter_fury_swipes_critical_1_of_5,
    multi(FURY_SWIPES, COUNTER, 5, 0, true)
);
both_sides!(
    counter_fury_swipes_critical_5_of_5,
    multi(FURY_SWIPES, COUNTER, 5, 4, true)
);
both_sides!(
    mirror_coat_fury_swipes_critical_1_of_5,
    multi(FURY_SWIPES, MIRROR_COAT, 5, 0, false)
);
both_sides!(
    mirror_coat_fury_swipes_critical_5_of_5,
    multi(FURY_SWIPES, MIRROR_COAT, 5, 4, false)
);
both_sides!(
    counter_bone_rush_critical_1_of_2,
    multi(BONE_RUSH, COUNTER, 2, 0, true)
);
both_sides!(
    counter_bone_rush_critical_2_of_2,
    multi(BONE_RUSH, COUNTER, 2, 1, true)
);
both_sides!(
    mirror_coat_bone_rush_critical_1_of_2,
    multi(BONE_RUSH, MIRROR_COAT, 2, 0, false)
);
both_sides!(
    mirror_coat_bone_rush_critical_2_of_2,
    multi(BONE_RUSH, MIRROR_COAT, 2, 1, false)
);
both_sides!(
    counter_bone_rush_critical_1_of_5,
    multi(BONE_RUSH, COUNTER, 5, 0, true)
);
both_sides!(
    counter_bone_rush_critical_5_of_5,
    multi(BONE_RUSH, COUNTER, 5, 4, true)
);
both_sides!(
    mirror_coat_bone_rush_critical_1_of_5,
    multi(BONE_RUSH, MIRROR_COAT, 5, 0, false)
);
both_sides!(
    mirror_coat_bone_rush_critical_5_of_5,
    multi(BONE_RUSH, MIRROR_COAT, 5, 4, false)
);
gen3_only! {
    both_sides!(
        counter_arm_thrust_critical_1_of_2,
        multi(ARM_THRUST, COUNTER, 2, 0, true)
    );
    both_sides!(
        counter_arm_thrust_critical_2_of_2,
        multi(ARM_THRUST, COUNTER, 2, 1, true)
    );
    both_sides!(
        mirror_coat_arm_thrust_critical_1_of_2,
        multi(ARM_THRUST, MIRROR_COAT, 2, 0, false)
    );
    both_sides!(
        mirror_coat_arm_thrust_critical_2_of_2,
        multi(ARM_THRUST, MIRROR_COAT, 2, 1, false)
    );
    both_sides!(
        counter_arm_thrust_critical_1_of_5,
        multi(ARM_THRUST, COUNTER, 5, 0, true)
    );
    both_sides!(
        counter_arm_thrust_critical_5_of_5,
        multi(ARM_THRUST, COUNTER, 5, 4, true)
    );
    both_sides!(
        mirror_coat_arm_thrust_critical_1_of_5,
        multi(ARM_THRUST, MIRROR_COAT, 5, 0, false)
    );
    both_sides!(
        mirror_coat_arm_thrust_critical_5_of_5,
        multi(ARM_THRUST, MIRROR_COAT, 5, 4, false)
    );
    both_sides!(
        counter_rock_blast_critical_1_of_2,
        multi(ROCK_BLAST, COUNTER, 2, 0, true)
    );
    both_sides!(
        counter_rock_blast_critical_2_of_2,
        multi(ROCK_BLAST, COUNTER, 2, 1, true)
    );
    both_sides!(
        mirror_coat_rock_blast_critical_1_of_2,
        multi(ROCK_BLAST, MIRROR_COAT, 2, 0, false)
    );
    both_sides!(
        mirror_coat_rock_blast_critical_2_of_2,
        multi(ROCK_BLAST, MIRROR_COAT, 2, 1, false)
    );
    both_sides!(
        counter_rock_blast_critical_1_of_5,
        multi(ROCK_BLAST, COUNTER, 5, 0, true)
    );
    both_sides!(
        counter_rock_blast_critical_5_of_5,
        multi(ROCK_BLAST, COUNTER, 5, 4, true)
    );
    both_sides!(
        mirror_coat_rock_blast_critical_1_of_5,
        multi(ROCK_BLAST, MIRROR_COAT, 5, 0, false)
    );
    both_sides!(
        mirror_coat_rock_blast_critical_5_of_5,
        multi(ROCK_BLAST, MIRROR_COAT, 5, 4, false)
    );
    both_sides!(
        counter_bullet_seed_critical_1_of_2,
        multi(BULLET_SEED, COUNTER, 2, 0, false)
    );
    both_sides!(
        counter_bullet_seed_critical_2_of_2,
        multi(BULLET_SEED, COUNTER, 2, 1, false)
    );
    both_sides!(
        mirror_coat_bullet_seed_critical_1_of_2,
        multi(BULLET_SEED, MIRROR_COAT, 2, 0, true)
    );
    both_sides!(
        mirror_coat_bullet_seed_critical_2_of_2,
        multi(BULLET_SEED, MIRROR_COAT, 2, 1, true)
    );
    both_sides!(
        counter_bullet_seed_critical_1_of_5,
        multi(BULLET_SEED, COUNTER, 5, 0, false)
    );
    both_sides!(
        counter_bullet_seed_critical_5_of_5,
        multi(BULLET_SEED, COUNTER, 5, 4, false)
    );
    both_sides!(
        mirror_coat_bullet_seed_critical_1_of_5,
        multi(BULLET_SEED, MIRROR_COAT, 5, 0, true)
    );
    both_sides!(
        mirror_coat_bullet_seed_critical_5_of_5,
        multi(BULLET_SEED, MIRROR_COAT, 5, 4, true)
    );
    both_sides!(
        counter_icicle_spear_critical_1_of_2,
        multi(ICICLE_SPEAR, COUNTER, 2, 0, false)
    );
    both_sides!(
        counter_icicle_spear_critical_2_of_2,
        multi(ICICLE_SPEAR, COUNTER, 2, 1, false)
    );
    both_sides!(
        mirror_coat_icicle_spear_critical_1_of_2,
        multi(ICICLE_SPEAR, MIRROR_COAT, 2, 0, true)
    );
    both_sides!(
        mirror_coat_icicle_spear_critical_2_of_2,
        multi(ICICLE_SPEAR, MIRROR_COAT, 2, 1, true)
    );
    both_sides!(
        counter_icicle_spear_critical_1_of_5,
        multi(ICICLE_SPEAR, COUNTER, 5, 0, false)
    );
    both_sides!(
        counter_icicle_spear_critical_5_of_5,
        multi(ICICLE_SPEAR, COUNTER, 5, 4, false)
    );
    both_sides!(
        mirror_coat_icicle_spear_critical_1_of_5,
        multi(ICICLE_SPEAR, MIRROR_COAT, 5, 0, true)
    );
    both_sides!(
        mirror_coat_icicle_spear_critical_5_of_5,
        multi(ICICLE_SPEAR, MIRROR_COAT, 5, 4, true)
    );
}
