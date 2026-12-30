use super::*;

fn incoming(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH]), mon(EEVEE, [GROWL]).hp(90)],
        mon(RAICHU, [QUICK_ATTACK]),
    )?;
    let t = play(&mut b, side, switch(2), QUICK_ATTACK)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).species, EEVEE);
    assert_eq!(t.after_first.active(side).hp, 90);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].target_slot, 2);
    assert!(t.after.active(side).hp < 90);
    assert_eq!(b.party(side, 1)?.hp, t.before.active(side).hp);
    Ok(())
}

both_sides!(priority_move_hits_the_incoming_member, incoming());

fn lead(status: Status) -> Result<Battle> {
    Battle::new(
        [
            mon(MEW, [SPLASH, SWORDS_DANCE, REFLECT]).status(status),
            mon(EEVEE, [SPLASH]),
        ],
        mon(MACHOP, [SPLASH, CONFUSE_RAY, LEECH_SEED]),
    )
}

fn toxic(change: bool, count: u8) -> Result<()> {
    let mut b = lead(Status::Toxic)?;
    b.turn(SPLASH, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().toxic_count, 2);
    if change {
        b.turn(switch(2), SPLASH)?;
        b.turn(switch(1), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
    }
    let expected = if change && crate::GEN == 2 {
        Status::Poison
    } else {
        Status::Toxic
    };
    assert_eq!(b.player().status, expected);
    if b.player().status == Status::Toxic {
        assert_eq!(b.player().toxic_count, count);
    }
    Ok(())
}

core_only! {
#[test]
fn bad_poison_on_return_follows_the_generation() -> Result<()> {
    toxic(true, if crate::GEN == 2 { 0 } else { 1 })
}
}
gen3_only! {
#[test]
#[ignore = "Gen3 converts bad poison to ordinary poison. See docs/regressions.md."]
fn bad_poison_on_return_follows_the_generation() -> Result<()> {
    toxic(true, if crate::GEN == 2 { 0 } else { 1 })
}
}

#[test]
fn bad_poison_advances_without_a_switch() -> Result<()> {
    toxic(false, 3)
}

fn sleep(change: bool, status: Status) -> Result<()> {
    let mut b = lead(Status::Sleep(3))?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().status, Status::Sleep(2));
    if change {
        b.turn(switch(2), SPLASH)?;
        b.turn(switch(1), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().status, status);
    Ok(())
}

#[test]
fn sleep_stops_on_the_bench() -> Result<()> {
    sleep(true, Status::Sleep(2))
}

#[test]
fn sleep_expires_for_the_active_member() -> Result<()> {
    sleep(false, Status::Healthy)
}

fn seed(action: Action, expected: bool) -> Result<()> {
    let mut b = lead(Status::Healthy)?;
    b.turn(SPLASH, LEECH_SEED)?;
    assert!(b.player().seeded());
    b.turn(action, SPLASH)?;
    assert_eq!(b.player().seeded(), expected);
    Ok(())
}

#[test]
fn a_switch_removes_leech_seed() -> Result<()> {
    seed(switch(2), false)
}

#[test]
fn the_active_member_keeps_leech_seed() -> Result<()> {
    seed(SPLASH.into(), true)
}

fn confusion(change: bool, expected: bool) -> Result<()> {
    let mut b = lead(Status::Healthy)?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    if change {
        b.turn(switch(2), SPLASH)?;
        b.turn(switch(1), SPLASH)?;
    }
    assert_eq!(b.player().confused(), expected);
    Ok(())
}

#[test]
fn confusion_ends_on_recall() -> Result<()> {
    confusion(true, false)
}

#[test]
fn confusion_stays_before_recall() -> Result<()> {
    confusion(false, true)
}

fn attack(change: bool, expected: i8) -> Result<()> {
    let mut b = lead(Status::Healthy)?;
    b.turn(SWORDS_DANCE, SPLASH)?;
    if change {
        b.turn(switch(2), SPLASH)?;
        b.turn(switch(1), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.player().stage(Attack), expected);
    Ok(())
}

#[test]
fn a_return_does_not_restore_the_attack_boost() -> Result<()> {
    attack(true, 0)
}

#[test]
fn the_attack_boost_stays_without_a_switch() -> Result<()> {
    attack(false, 2)
}

fn screen(first: Move, expected: u8) -> Result<()> {
    let mut b = lead(Status::Healthy)?;
    b.turn(first, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().reflect, expected);
    Ok(())
}

#[test]
fn reflect_protects_the_next_member() -> Result<()> {
    screen(REFLECT, 3)
}

#[test]
fn no_screen_without_reflect() -> Result<()> {
    screen(SPLASH, 0)
}

fn pp(first: Move, spent: u8) -> Result<()> {
    let mut b = lead(Status::Healthy)?;
    let start = b.player().pp(SWORDS_DANCE);
    b.turn(first, SPLASH)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(switch(1), SPLASH)?;
    assert_eq!(b.player().pp(SWORDS_DANCE), start - spent);
    Ok(())
}

#[test]
fn a_switch_does_not_restore_spent_pp() -> Result<()> {
    pp(SWORDS_DANCE, 1)
}

#[test]
fn a_switch_preserves_unused_pp() -> Result<()> {
    pp(SPLASH, 0)
}
