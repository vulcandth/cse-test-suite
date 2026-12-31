//! Regression cases for CSE's multiplayer fixes. Each test exercises
//! the sending trainer and the partner executing the received action.
use super::*;

fn present(side: Side, power_roll: u8, damage: u16) -> Result<()> {
    let a = mon(PIKACHU, [PRESENT]);
    let b = mon(SNORLAX, [SPLASH]).hp(100);
    let club = if side == Player {
        pair(a, b)?
    } else {
        pair(b, a)?
    };
    // Hit, no critical, power choice, then 234/255 on Core or 90% on Gen3.
    let mut battle = club.battle(Some([100, 200, power_roll, 213, 0, 0, 0, 0, 0, 0]))?;
    let t = play(&mut battle, side, PRESENT, SPLASH)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(
        (local.after.opponent.hp, remote.after.player.hp),
        (100 - damage, 100 - damage)
    );
    assert_eq!(local.hits[0].damage(), damage);
    synced(&t);
    Ok(())
}

// Level 50, Attack 75 and Defense 85 give 17, 33 and 48 before variation.
both_sides!(present_uses_40_power, present(50, 15));
both_sides!(
    present_uses_80_power,
    present(150, if crate::GEN == 2 { 30 } else { 29 })
);
both_sides!(
    present_uses_120_power,
    present(190, if crate::GEN == 2 { 44 } else { 43 })
);

fn healing(side: Side) -> Result<()> {
    let a = mon(PIKACHU, [PRESENT]);
    let b = mon(SNORLAX, [SPLASH]).hp(100);
    let club = if side == Player {
        pair(a, b)?
    } else {
        pair(b, a)?
    };
    let mut battle = club.battle(Some([100, 200, 220, 213, 0, 0, 0, 0, 0, 0]))?;
    let t = play(&mut battle, side, PRESENT, SPLASH)?;
    assert!(t.view(side).hits.is_empty());
    assert_eq!(t.view(side).after.opponent.hp, 158);
    synced(&t);
    Ok(())
}
both_sides!(present_can_still_heal, healing());

fn beat_up(side: Side, hp: u16, status: Status, hits: usize) -> Result<()> {
    let party = [
        mon(SNEASEL, [BEAT_UP]),
        mon(SNORLAX, [SPLASH]).level(100).hp(hp).status(status),
        mon(MEWTWO, [PSYCHIC_M]),
    ];
    let mut b = start(side, party, wall())?;
    let t = play(&mut b, side, BEAT_UP, SPLASH)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!((local.hits.len(), remote.hits.len()), (hits, hits));
    assert_eq!(local.after.player.pp(BEAT_UP), 9);
    synced(&t);
    Ok(())
}

// In original Crystal, the low HP byte can be mistaken for the active
// slot number. At 256 HP the reserve must still use its own status.
both_sides!(
    beat_up_skips_a_poisoned_reserve_at_255,
    beat_up(255, Status::Poison, 2)
);
both_sides!(
    beat_up_skips_a_poisoned_reserve_at_256,
    beat_up(256, Status::Poison, 2)
);
both_sides!(
    beat_up_skips_a_poisoned_reserve_at_257,
    beat_up(257, Status::Poison, 2)
);
both_sides!(
    beat_up_uses_a_healthy_reserve_at_256,
    beat_up(256, Status::Healthy, 3)
);
