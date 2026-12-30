use super::*;

fn incoming(
    side: Side,
    target: Species,
    setup: Move,
    attack: Move,
    reply: Move,
    sub: u16,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(target, [reply, SUBSTITUTE, SPLASH]),
        mon(MEW, [attack, SPLASH]).level(40),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, reply, attack)?;
    let h = t.hits[0];
    assert_eq!(h.movement, attack);
    assert_eq!(h.hit_substitute, setup == SUBSTITUTE);
    assert_eq!(h.substitute_before, sub);
    assert_eq!(h.substitute_after, sub.saturating_sub(40));
    assert_eq!(h.damage(), if sub == 0 { 40 } else { 0 });
    check(&t, side, reply, if sub == 0 { 80 } else { 0 });
    Ok(())
}
both_sides!(
    counter_blocked_when_excess,
    incoming(NIDOKING, SUBSTITUTE, SEISMIC_TOSS, COUNTER, 39)
);
both_sides!(
    counter_returns_direct_hit_on_nidoking,
    incoming(NIDOKING, SPLASH, SEISMIC_TOSS, COUNTER, 0)
);
both_sides!(
    counter_blocked_when_exact,
    incoming(FERALIGATR, SUBSTITUTE, SEISMIC_TOSS, COUNTER, 40)
);
both_sides!(
    counter_returns_direct_hit_on_feraligatr,
    incoming(FERALIGATR, SPLASH, SEISMIC_TOSS, COUNTER, 0)
);
both_sides!(
    counter_blocked_when_survives,
    incoming(ARCANINE, SUBSTITUTE, SEISMIC_TOSS, COUNTER, 41)
);
both_sides!(
    counter_returns_direct_hit_on_arcanine,
    incoming(ARCANINE, SPLASH, SEISMIC_TOSS, COUNTER, 0)
);
both_sides!(
    mirror_coat_blocked_when_excess,
    incoming(NIDOKING, SUBSTITUTE, DRAGON_RAGE, MIRROR_COAT, 39)
);
both_sides!(
    mirror_coat_returns_direct_hit_on_nidoking,
    incoming(NIDOKING, SPLASH, DRAGON_RAGE, MIRROR_COAT, 0)
);
both_sides!(
    mirror_coat_blocked_when_exact,
    incoming(FERALIGATR, SUBSTITUTE, DRAGON_RAGE, MIRROR_COAT, 40)
);
both_sides!(
    mirror_coat_returns_direct_hit_on_feraligatr,
    incoming(FERALIGATR, SPLASH, DRAGON_RAGE, MIRROR_COAT, 0)
);
both_sides!(
    mirror_coat_blocked_when_survives,
    incoming(ARCANINE, SUBSTITUTE, DRAGON_RAGE, MIRROR_COAT, 41)
);
both_sides!(
    mirror_coat_returns_direct_hit_on_arcanine,
    incoming(ARCANINE, SPLASH, DRAGON_RAGE, MIRROR_COAT, 0)
);

fn outgoing(side: Side, attack: Move, reply: Move, level: u8, damage: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply, SPLASH]),
        mon(SNORLAX, [attack, SUBSTITUTE]).level(level),
    )?;
    let setup = play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let holder = setup.after.active(side.other());
    assert!(holder.substitute_hp > 0);
    let t = play(&mut b, side, reply, attack)?;
    assert_eq!(t.hits.len(), 2);
    let (first, second) = (t.hits[0], t.hits[1]);
    assert_eq!(first.damage(), damage);
    assert_eq!(second.movement, reply);
    assert!(second.hit_substitute);
    assert_eq!(second.damage(), 0);
    let expected = holder.substitute_hp.saturating_sub(2 * damage);
    assert_eq!(second.substitute_after, expected);
    assert_eq!(t.after.active(side.other()).hp, holder.hp);
    assert_eq!(t.after.active(side.other()).substitute_hp, expected);
    assert_eq!(expected == 0, level < 50);
    Ok(())
}
both_sides!(
    counter_leaves_the_attackers_substitute,
    outgoing(SONICBOOM, COUNTER, 50, 20)
);
both_sides!(
    counter_breaks_the_attackers_substitute,
    outgoing(SONICBOOM, COUNTER, 30, 20)
);
both_sides!(
    mirror_coat_leaves_the_attackers_substitute,
    outgoing(DRAGON_RAGE, MIRROR_COAT, 100, 40)
);
both_sides!(
    mirror_coat_breaks_the_attackers_substitute,
    outgoing(DRAGON_RAGE, MIRROR_COAT, 40, 40)
);

fn spill(side: Side, level: u8, returns: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SUBSTITUTE, COUNTER]),
        mon(MEW, [SPLASH, DOUBLE_KICK]).level(level),
    )?;
    play(&mut b, side, SUBSTITUTE, SPLASH)?;
    let t = play(&mut b, side, COUNTER, DOUBLE_KICK)?;
    let hits = t.hits_by(side.other()).collect::<Vec<_>>();
    assert_eq!(hits.len(), 2);
    assert!(hits[0].hit_substitute);
    assert_eq!(hits[1].hit_substitute, !returns);
    check(
        &t,
        side,
        COUNTER,
        if returns { 2 * hits[1].damage() } else { 0 },
    );
    Ok(())
}
both_sides!(counter_returns_the_kick_after_a_break, spill(75, true));
both_sides!(
    counter_rejects_both_kicks_when_the_second_breaks,
    spill(50, false)
);
