use super::*;

// Accuracy bytes on both CSE targets encode the move percentage out of 255.
// Compare a move's last successful roll and its first miss.
fn check(side: Side, attack: Move, limit: u8, hit: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [attack]).level(35), mon(SNORLAX, [SPLASH]))?;
    let roll = limit - u8::from(hit);
    let t = play(b.accuracy_roll(side, roll), side, attack, SPLASH)?;
    assert_eq!(
        t.accuracy_checks,
        [AccuracyCheck {
            user: side,
            movement: attack,
            limit,
            roll
        }]
    );
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    assert_eq!(
        t.after.active(side).pp(attack),
        t.before.active(side).pp(attack) - 1
    );
    Ok(())
}

both_sides!(tackle_just_below_limit, check(TACKLE, 242, true));
both_sides!(tackle_at_limit, check(TACKLE, 242, false));
both_sides!(rock_slide_just_below_limit, check(ROCK_SLIDE, 229, true));
both_sides!(rock_slide_at_limit, check(ROCK_SLIDE, 229, false));
both_sides!(fire_blast_just_below_limit, check(FIRE_BLAST, 216, true));
both_sides!(fire_blast_at_limit, check(FIRE_BLAST, 216, false));
both_sides!(hydro_pump_just_below_limit, check(HYDRO_PUMP, 204, true));
both_sides!(hydro_pump_at_limit, check(HYDRO_PUMP, 204, false));
both_sides!(iron_tail_just_below_limit, check(IRON_TAIL, 191, true));
both_sides!(iron_tail_at_limit, check(IRON_TAIL, 191, false));
both_sides!(thunder_just_below_limit, check(THUNDER, 178, true));
both_sides!(thunder_at_limit, check(THUNDER, 178, false));
both_sides!(zap_cannon_just_below_limit, check(ZAP_CANNON, 127, true));
both_sides!(zap_cannon_at_limit, check(ZAP_CANNON, 127, false));

fn perfect(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [WATER_GUN]), mon(SNORLAX, [SPLASH]))?;
    let t = play(test_roll(&mut b, 255), side, WATER_GUN, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.hits_by(side).count(), 1);
    Ok(())
}
both_sides!(a_full_accuracy_move_needs_no_draw, perfect());
