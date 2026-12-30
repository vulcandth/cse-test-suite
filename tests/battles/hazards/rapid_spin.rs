use super::*;

fn clear(side: Side, target: Species, response: Move, retained: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, RAPID_SPIN]),
        mon(target, [SPIKES, PROTECT, SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPIKES)?;
    assert_eq!(t.after.active(side).spikes, 1);
    let t = play(&mut b, side, RAPID_SPIN, response)?;
    assert_eq!(t.after.active(side).spikes, u8::from(retained));
    Ok(())
}

both_sides!(a_hit_removes_spikes, clear(EEVEE, SPLASH, false));
both_sides!(a_ghost_prevents_removal, clear(GASTLY, SPLASH, true));
both_sides!(protect_prevents_removal, clear(EEVEE, PROTECT, true));
