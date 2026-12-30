use super::*;

fn kick(side: Side, level: u8, setup: Move, blocked: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [DOUBLE_KICK, SPLASH]).level(level),
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    let start = play(&mut b, side, SPLASH, setup)?;
    let target = side.other();
    let mut hp = start.after.active(target).hp;
    let mut sub = if setup == SUBSTITUTE { 58 } else { 0 };
    assert_eq!(start.after.active(target).substitute_hp, sub);
    let t = play(&mut b, side, DOUBLE_KICK, SPLASH)?;
    assert_eq!(t.hits.len(), 2);
    for (index, h) in t.hits.iter().enumerate() {
        assert_eq!(h.hit_substitute, index < blocked);
        assert_eq!((h.hp_before, h.substitute_before), (hp, sub));
        if h.hit_substitute {
            assert_eq!(h.damage(), 0);
            assert!(h.substitute_damage() > 0);
        } else {
            assert!(h.damage() > 0);
            assert_eq!(h.substitute_damage(), 0);
        }
        hp = h.hp_after;
        sub = h.substitute_after;
    }
    assert_eq!(t.after.active(target).hp, hp);
    assert_eq!(t.after.active(target).substitute_hp, sub);
    assert_eq!(sub > 0, level == 35 && setup == SUBSTITUTE);
    Ok(())
}
both_sides!(first_kick_breaks_the_substitute, kick(75, SUBSTITUTE, 1));
both_sides!(both_kicks_hit_the_holder, kick(75, SPLASH, 0));
both_sides!(second_kick_breaks_the_substitute, kick(50, SUBSTITUTE, 2));
both_sides!(
    two_kicks_leave_the_substitute_intact,
    kick(35, SUBSTITUTE, 2)
);

fn fixed(side: Side, movement: Move, level: u8, remaining: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement, SPLASH]).level(level),
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    assert_eq!(h.damage(), 0);
    assert_eq!(h.substitute_before, 58);
    assert_eq!(h.substitute_after, remaining);
    assert_eq!(h.substitute_damage(), 58 - remaining);
    assert_eq!(t.after.active(side.other()).substitute_hp, remaining);
    assert_eq!(t.after.active(side.other()).hp, 177);
    Ok(())
}
both_sides!(one_hp_left_keeps_the_substitute, fixed(SEISMIC_TOSS, 57, 1));
both_sides!(
    exact_damage_breaks_the_substitute,
    fixed(SEISMIC_TOSS, 58, 0)
);
both_sides!(
    extra_damage_stops_at_the_substitute,
    fixed(SEISMIC_TOSS, 59, 0)
);
both_sides!(
    false_swipe_breaks_the_substitute,
    fixed(FALSE_SWIPE, 100, 0)
);
both_sides!(dragon_rage_removes_forty, fixed(DRAGON_RAGE, 50, 18));

fn renew(side: Side, level: u8, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SEISMIC_TOSS, SPLASH]).level(level),
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    play(&mut b, side, SEISMIC_TOSS, SPLASH)?;
    let t = play(&mut b, side, SPLASH, SUBSTITUTE)?;
    assert_eq!(t.after.active(side.other()).substitute_hp, hp);
    assert_eq!(
        t.after.active(side.other()).hp,
        if level == 58 { 119 } else { 177 }
    );
    Ok(())
}
both_sides!(a_new_substitute_starts_at_full_hp, renew(58, 58));
both_sides!(an_existing_substitute_keeps_its_damage, renew(57, 1));
