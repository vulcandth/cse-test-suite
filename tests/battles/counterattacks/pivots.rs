use super::*;

fn withdraw(side: Side, reply: Move, attack: Move, manual: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply, SPLASH]),
        [mon(MEW, [attack, BATON_PASS]), mon(EEVEE, [SPLASH])],
    )?;
    let first = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(first.hits.len(), 1);
    let t = if manual {
        play(&mut b, side, reply, switch(2))?
    } else {
        play(b.send_in(side.other(), 2), side, reply, BATON_PASS)?
    };
    assert_eq!(t.after.active(side.other()).slot, 2);
    assert!(t.hits.is_empty());
    assert_eq!(
        t.after.active(side).pp(reply) + 1,
        t.before.active(side).pp(reply)
    );
    Ok(())
}
both_sides!(
    counter_fails_after_a_manual_switch,
    withdraw(COUNTER, TACKLE, true)
);
both_sides!(
    mirror_coat_fails_after_a_manual_switch,
    withdraw(MIRROR_COAT, WATER_GUN, true)
);
both_sides!(
    counter_fails_after_baton_pass,
    withdraw(COUNTER, TACKLE, false)
);
both_sides!(
    mirror_coat_fails_after_baton_pass,
    withdraw(MIRROR_COAT, WATER_GUN, false)
);
