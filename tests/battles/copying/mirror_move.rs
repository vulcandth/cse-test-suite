use super::*;

fn bird() -> Mon {
    mon(PIDGEY, [SPLASH, MIRROR_MOVE]).pp(MIRROR_MOVE, 3)
}

fn attack(side: Side, choice: Move, learned: Move) -> Result<()> {
    let user = mon(PIDGEY, [SPLASH, learned, MIRROR_MOVE]).pp(MIRROR_MOVE, 3);
    let mut b = battle(side, user, mon(JOLTEON, [choice]))?;
    let t = play(&mut b, side, MIRROR_MOVE, choice)?;
    assert_eq!(t.first, side.other());
    let success = learned != choice || crate::GEN == 3;
    assert_eq!(t.hits_by(side.other()).next().unwrap().movement, choice);
    assert_eq!(
        t.hits_by(side).next().map(|h| h.movement),
        success.then_some(choice)
    );
    assert_eq!(
        t.after.active(side).pp(learned),
        t.before.active(side).pp(learned)
    );
    assert_eq!(t.after.active(side).pp(MIRROR_MOVE), 2);
    assert_eq!(b.party(side, 1)?.pp(MIRROR_MOVE), 2);
    assert_eq!(t.after.active(side).moves, t.before.active(side).moves);
    Ok(())
}
fn first(side: Side, level: u8) -> Result<()> {
    let mut b = battle(side, bird().level(level), mon(EEVEE, [GROWL]).level(50))?;
    let t = play(&mut b, side, MIRROR_MOVE, GROWL)?;
    assert_eq!(t.first == side, level == 100);
    assert_eq!(
        t.after.active(side.other()).stage(Attack),
        if level == 100 { 0 } else { -1 }
    );
    assert_eq!(t.after.active(side).stage(Attack), -1);
    assert_eq!(t.after.active(side).pp(MIRROR_MOVE), 2);
    Ok(())
}

fn self_target(side: Side, choice: Move, stat: Stat, delta: i8) -> Result<()> {
    let mut b = battle(side, bird(), mon(JOLTEON, [choice]))?;
    let t = play(&mut b, side, MIRROR_MOVE, choice)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side.other()).stage(stat), delta);
    assert_eq!(
        t.after.active(side).stage(stat),
        if crate::GEN == 2 { delta } else { 0 }
    );
    assert_eq!(t.after.active(side).pp(MIRROR_MOVE), 2);
    Ok(())
}

fn received(side: Side, second: Move, first: Move) -> Result<()> {
    let foe = mon(JOLTEON, [TACKLE, POUND, HARDEN, SPLASH]);
    let mut b = battle(side, bird(), [foe.clone(), foe])?;
    let t = play(&mut b, side, SPLASH, first)?;
    assert_eq!(t.hits_by(side.other()).count(), 1);
    let choice = if second == NO_MOVE {
        switch(2)
    } else {
        Action::Move(second)
    };
    let t = play(&mut b, side, MIRROR_MOVE, choice)?;
    let expected = match second {
        TACKLE | POUND => Some(second),
        _ if crate::GEN == 3 => Some(first),
        _ => None,
    };
    assert_eq!(t.hits_by(side).next().map(|h| h.movement), expected);
    assert_eq!(
        t.after.active(side).stage(Defense),
        i8::from(second == HARDEN && crate::GEN == 2)
    );
    assert_eq!(b.party(side, 1)?.pp(MIRROR_MOVE), 2);
    Ok(())
}

fn misses(side: Side, roll: u8) -> Result<()> {
    let mut b = battle(side, bird(), mon(JOLTEON, [TACKLE]))?;
    let t = play(
        b.accuracy_roll(side.other(), roll),
        side,
        MIRROR_MOVE,
        TACKLE,
    )?;
    assert_eq!(t.hits_by(side.other()).count(), usize::from(roll == 0));
    assert_eq!(
        t.hits_by(side).count(),
        usize::from(roll == 0 || crate::GEN == 2)
    );
    Ok(())
}
fn banned(side: Side, choice: Move) -> Result<()> {
    let mut b = battle(side, bird(), mon(JOLTEON, [choice]))?;
    if choice == METRONOME {
        b.metronome([SWORDS_DANCE]);
    }
    let t = play(&mut b, side, MIRROR_MOVE, choice)?;
    assert_eq!(t.first, side.other());
    t.messages.assert_contains("MirrorMoveFailedText");
    let a = t.after.active(side);
    assert!(!a.transformed());
    assert_eq!(a.moves, t.before.active(side).moves);
    assert_eq!(a.stage(Attack), 0);
    assert_eq!(a.pp(MIRROR_MOVE), 2);
    Ok(())
}
both_sides!(before_any_move_was_used, first(100));
both_sides!(after_receiving_growl, first(30));
both_sides!(
    after_a_missed_tackle,
    misses(255),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(after_a_landed_tackle, misses(0));
both_sides!(
    pound_when_the_user_knows_pound,
    attack(POUND, POUND),
    ignore_gen3 = "The user already knows the incoming move. See docs/regressions.md."
);
both_sides!(pound_when_the_user_knows_scratch, attack(POUND, SCRATCH));
both_sides!(
    tackle_when_the_user_knows_tackle,
    attack(TACKLE, TACKLE),
    ignore_gen3 = "The user already knows the incoming move. See docs/regressions.md."
);
both_sides!(tackle_when_the_user_knows_scratch, attack(TACKLE, SCRATCH));
both_sides!(
    quick_attack_when_the_user_knows_quick_attack,
    attack(QUICK_ATTACK, QUICK_ATTACK),
    ignore_gen3 = "The user already knows the incoming move. See docs/regressions.md."
);
both_sides!(
    quick_attack_when_the_user_knows_scratch,
    attack(QUICK_ATTACK, SCRATCH)
);
both_sides!(
    water_gun_when_the_user_knows_water_gun,
    attack(WATER_GUN, WATER_GUN),
    ignore_gen3 = "The user already knows the incoming move. See docs/regressions.md."
);
both_sides!(
    water_gun_when_the_user_knows_scratch,
    attack(WATER_GUN, SCRATCH)
);

both_sides!(
    after_harden,
    self_target(HARDEN, Defense, 1),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    after_defense_curl,
    self_target(DEFENSE_CURL, Defense, 1),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    after_swords_dance,
    self_target(SWORDS_DANCE, Attack, 2),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    after_agility,
    self_target(AGILITY, Speed, 2),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    after_growth,
    self_target(GROWTH, SpAttack, 1),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);

both_sides!(
    pound_then_harden,
    received(HARDEN, POUND),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    pound_then_splash,
    received(SPLASH, POUND),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    pound_then_a_switch,
    received(NO_MOVE, POUND),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(pound_then_tackle, received(TACKLE, POUND));
both_sides!(pound_then_pound, received(POUND, POUND));
both_sides!(
    tackle_then_harden,
    received(HARDEN, TACKLE),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    tackle_then_splash,
    received(SPLASH, TACKLE),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(
    tackle_then_a_switch,
    received(NO_MOVE, TACKLE),
    ignore_gen3 = "Mirror Move reads the last action instead of the last eligible move received. See docs/regressions.md."
);
both_sides!(tackle_then_tackle, received(TACKLE, TACKLE));
both_sides!(tackle_then_pound, received(POUND, TACKLE));

both_sides!(cannot_call_mimic, banned(MIMIC));
both_sides!(cannot_call_sketch, banned(SKETCH));
both_sides!(cannot_call_metronome, banned(METRONOME));
both_sides!(cannot_call_mirror_move, banned(MIRROR_MOVE));
both_sides!(cannot_call_sleep_talk, banned(SLEEP_TALK));
both_sides!(cannot_call_transform, banned(TRANSFORM));

gen3_only! {
    both_sides!(
        water_pulse_when_the_user_knows_water_pulse,
        attack(WATER_PULSE, WATER_PULSE),
        ignore_gen3 = "The user already knows the incoming move. See docs/regressions.md."
    );
    both_sides!(
        water_pulse_when_the_user_knows_scratch,
        attack(WATER_PULSE, SCRATCH)
    );
}
