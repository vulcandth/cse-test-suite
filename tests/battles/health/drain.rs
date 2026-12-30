use super::*;

fn target(movement: Move, hp: u16) -> Mon {
    let status = if movement == DREAM_EATER {
        Status::Sleep(4)
    } else {
        Status::Healthy
    };
    mon(EEVEE, [SPLASH]).level(20).hp(hp).status(status)
}

// The knockout caps the drain at the target's current HP.
fn last(side: Side, movement: Move, hp: u16, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).level(75).hp(80),
        target(movement, hp),
    )?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), hp);
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(t.after.active(side).hp, 80 + expected);
    Ok(())
}
fn cap(side: Side, movement: Move, start: u16) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]).hp(start), target(movement, 12))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits[0].damage(), 12);
    assert_eq!(t.after.active(side).hp, 175);
    Ok(())
}

fn ordinary(side: Side, movement: Move, crit: bool) -> Result<()> {
    let other = mon(SNORLAX, [SPLASH]).status(if movement == DREAM_EATER {
        Status::Sleep(4)
    } else {
        Status::Healthy
    });
    let mut b = battle(side, mon(MEW, [movement]).hp(5), other)?;
    let t = play(
        b.critical_roll(side, if crit { 0 } else { 255 }),
        side,
        movement,
        SPLASH,
    )?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].critical, crit);
    assert!(t.after.active(side.other()).hp > 0);
    let amount = t.hits[0].damage();
    assert!(amount > 1);
    assert_eq!(t.after.active(side).hp, 5 + amount / 2);
    Ok(())
}
both_sides!(absorb_last_1_hp, last(ABSORB, 1, 1));
both_sides!(absorb_last_2_hp, last(ABSORB, 2, 1));
both_sides!(absorb_last_3_hp, last(ABSORB, 3, 1));
both_sides!(absorb_last_4_hp, last(ABSORB, 4, 2));
both_sides!(absorb_last_15_hp, last(ABSORB, 15, 7));
both_sides!(absorb_last_16_hp, last(ABSORB, 16, 8));
both_sides!(absorb_last_17_hp, last(ABSORB, 17, 8));
both_sides!(absorb_last_20_hp, last(ABSORB, 20, 10));
both_sides!(absorb_at_169_hp, cap(ABSORB, 169));
both_sides!(absorb_at_174_hp, cap(ABSORB, 174));
both_sides!(absorb_at_175_hp, cap(ABSORB, 175));
both_sides!(absorb_nonlethal, ordinary(ABSORB, false));
both_sides!(absorb_critical, ordinary(ABSORB, true));
both_sides!(mega_drain_last_1_hp, last(MEGA_DRAIN, 1, 1));
both_sides!(mega_drain_last_2_hp, last(MEGA_DRAIN, 2, 1));
both_sides!(mega_drain_last_3_hp, last(MEGA_DRAIN, 3, 1));
both_sides!(mega_drain_last_4_hp, last(MEGA_DRAIN, 4, 2));
both_sides!(mega_drain_last_15_hp, last(MEGA_DRAIN, 15, 7));
both_sides!(mega_drain_last_16_hp, last(MEGA_DRAIN, 16, 8));
both_sides!(mega_drain_last_17_hp, last(MEGA_DRAIN, 17, 8));
both_sides!(mega_drain_last_20_hp, last(MEGA_DRAIN, 20, 10));
both_sides!(mega_drain_at_169_hp, cap(MEGA_DRAIN, 169));
both_sides!(mega_drain_at_174_hp, cap(MEGA_DRAIN, 174));
both_sides!(mega_drain_at_175_hp, cap(MEGA_DRAIN, 175));
both_sides!(mega_drain_nonlethal, ordinary(MEGA_DRAIN, false));
both_sides!(mega_drain_critical, ordinary(MEGA_DRAIN, true));
both_sides!(giga_drain_last_1_hp, last(GIGA_DRAIN, 1, 1));
both_sides!(giga_drain_last_2_hp, last(GIGA_DRAIN, 2, 1));
both_sides!(giga_drain_last_3_hp, last(GIGA_DRAIN, 3, 1));
both_sides!(giga_drain_last_4_hp, last(GIGA_DRAIN, 4, 2));
both_sides!(giga_drain_last_15_hp, last(GIGA_DRAIN, 15, 7));
both_sides!(giga_drain_last_16_hp, last(GIGA_DRAIN, 16, 8));
both_sides!(giga_drain_last_17_hp, last(GIGA_DRAIN, 17, 8));
both_sides!(giga_drain_last_20_hp, last(GIGA_DRAIN, 20, 10));
both_sides!(giga_drain_at_169_hp, cap(GIGA_DRAIN, 169));
both_sides!(giga_drain_at_174_hp, cap(GIGA_DRAIN, 174));
both_sides!(giga_drain_at_175_hp, cap(GIGA_DRAIN, 175));
both_sides!(giga_drain_nonlethal, ordinary(GIGA_DRAIN, false));
both_sides!(giga_drain_critical, ordinary(GIGA_DRAIN, true));
both_sides!(leech_life_last_1_hp, last(LEECH_LIFE, 1, 1));
both_sides!(leech_life_last_2_hp, last(LEECH_LIFE, 2, 1));
both_sides!(leech_life_last_3_hp, last(LEECH_LIFE, 3, 1));
both_sides!(leech_life_last_4_hp, last(LEECH_LIFE, 4, 2));
both_sides!(leech_life_last_15_hp, last(LEECH_LIFE, 15, 7));
both_sides!(leech_life_last_16_hp, last(LEECH_LIFE, 16, 8));
both_sides!(leech_life_last_17_hp, last(LEECH_LIFE, 17, 8));
both_sides!(leech_life_last_20_hp, last(LEECH_LIFE, 20, 10));
both_sides!(leech_life_at_169_hp, cap(LEECH_LIFE, 169));
both_sides!(leech_life_at_174_hp, cap(LEECH_LIFE, 174));
both_sides!(leech_life_at_175_hp, cap(LEECH_LIFE, 175));
both_sides!(leech_life_nonlethal, ordinary(LEECH_LIFE, false));
both_sides!(leech_life_critical, ordinary(LEECH_LIFE, true));
both_sides!(dream_eater_last_1_hp, last(DREAM_EATER, 1, 1));
both_sides!(dream_eater_last_2_hp, last(DREAM_EATER, 2, 1));
both_sides!(dream_eater_last_3_hp, last(DREAM_EATER, 3, 1));
both_sides!(dream_eater_last_4_hp, last(DREAM_EATER, 4, 2));
both_sides!(dream_eater_last_15_hp, last(DREAM_EATER, 15, 7));
both_sides!(dream_eater_last_16_hp, last(DREAM_EATER, 16, 8));
both_sides!(dream_eater_last_17_hp, last(DREAM_EATER, 17, 8));
both_sides!(dream_eater_last_20_hp, last(DREAM_EATER, 20, 10));
both_sides!(dream_eater_at_169_hp, cap(DREAM_EATER, 169));
both_sides!(dream_eater_at_174_hp, cap(DREAM_EATER, 174));
both_sides!(dream_eater_at_175_hp, cap(DREAM_EATER, 175));
both_sides!(dream_eater_nonlethal, ordinary(DREAM_EATER, false));
both_sides!(dream_eater_critical, ordinary(DREAM_EATER, true));
