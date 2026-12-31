//! Dive and Defense Curl use adjacent bits in the second substatus byte.
use super::*;

// Two level 50 Mew have equal special stats and no Water bonus. At the
// highest roll, damage is floor(22 * power / 50) + 2. Only power doubles.
fn water(side: Side, setup: Move, attack: Move, damage: u16) -> Result<()> {
    let mut b = builder(side, mon(MEW, [attack]), mon(MEW, [DIVE, SPLASH]))
        .stage(side.other(), Speed, 1)
        .start()?;
    let t = play(&mut b, side, attack, setup)?;
    assert_eq!(t.first, side.other());
    let target = t.after_first.active(side.other());
    assert_eq!(target.diving(), setup == DIVE);
    assert!(!target.airborne() && !target.underground());
    assert_eq!(t.hits_by(side).next().map(|h| h.damage()), Some(damage));
    Ok(())
}

both_sides!(surf_at_the_surface, water(SPLASH, SURF, 43));
both_sides!(surf_underwater, water(DIVE, SURF, 85));
both_sides!(whirlpool_at_the_surface, water(SPLASH, WHIRLPOOL, 8));
both_sides!(whirlpool_underwater, water(DIVE, WHIRLPOOL, 15));

fn curl(side: Side, setup: Move) -> Result<()> {
    let user = mon(MEW, [DIVE, DEFENSE_CURL, SPLASH]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, DIVE, SPLASH)?;
    let user = t.after.active(side);
    assert!(user.diving());
    assert_eq!(user.curled(), setup == DEFENSE_CURL);
    let t = play(&mut b, side, Continue, SPLASH)?;
    let user = t.after.active(side);
    assert!(!user.diving());
    assert_eq!(user.curled(), setup == DEFENSE_CURL);
    Ok(())
}
both_sides!(dive_preserves_defense_curl, curl(DEFENSE_CURL));
both_sides!(dive_does_not_set_defense_curl, curl(SPLASH));
