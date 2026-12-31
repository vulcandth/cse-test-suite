use super::*;

fn slowed(side: Side, first: Move) -> Result<Battle> {
    let user = gender(
        mon(DODRIO, [SPLASH, SWORDS_DANCE]).status(Paralysis),
        side == Player,
    );
    let other = gender(mon(SNORLAX, [SPLASH, first]).level(10), side == Opponent);
    let mut b = battle(side, user, other)?;
    let t = play(
        b.rolls([64]).optional_roll_for(CONFUSE, 3),
        side,
        SPLASH,
        first,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).confused(), first == CONFUSE_RAY);
    assert_eq!(t.after.active(side).attracted(), first == ATTRACT);
    Ok(b)
}

fn confusion(side: Side, roll: u8, paralysis: u8, stage: i8) -> Result<()> {
    let mut b = slowed(side, CONFUSE_RAY)?;
    let t = play(
        b.rolls([roll])
            .optional_roll_for("BattleCommand_DamageVariation.loop", 255)
            .optional_rolls([paralysis]),
        side,
        SWORDS_DANCE,
        SPLASH,
    )?;
    assert_eq!(t.messages.has("HurtItselfText"), roll < 128);
    assert_eq!(
        t.messages.has("FullyParalyzedText"),
        roll >= 128 && paralysis < 64
    );
    assert_eq!(t.optional_rolls.len(), usize::from(roll >= 128));
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}
both_sides!(self_hit_skips_paralysis, confusion(127, 0, 0));
both_sides!(
    paralysis_after_a_successful_confusion_check,
    confusion(128, 0, 0)
);
both_sides!(
    both_confusion_and_paralysis_permit_a_move,
    confusion(128, 64, 2)
);

fn attraction(side: Side, love: u8, paralysis: u8, stage: i8) -> Result<()> {
    let mut b = slowed(side, ATTRACT)?;
    let gen3 = crate::GEN == 3;
    let rolls = if gen3 {
        [paralysis, love]
    } else {
        [love, paralysis]
    };
    let t = play(b.optional_rolls(rolls), side, SWORDS_DANCE, SPLASH)?;
    let infatuated = love >= 128 && (!gen3 || paralysis >= 64);
    let paralyzed = paralysis < 64 && (gen3 || love < 128);
    assert_eq!(t.messages.has("InfatuationText"), infatuated);
    assert_eq!(t.messages.has("FullyParalyzedText"), paralyzed);
    let stopped_early = if gen3 { paralyzed } else { infatuated };
    assert_eq!(t.optional_rolls.len(), if stopped_early { 1 } else { 2 });
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}
core_only! {
    both_sides!(attraction_skips_paralysis, attraction(128, 0, 0));
    both_sides!(
        paralysis_after_a_successful_attraction_check,
        attraction(0, 0, 0)
    );
    both_sides!(
        both_attraction_and_paralysis_permit_a_move,
        attraction(0, 64, 2)
    );
}
gen3_only! {
    both_sides!(
        paralysis_skips_attraction,
        attraction(128, 0, 0),
        ignore_gen3 = "Gen3 checks attraction before paralysis. See docs/regressions.md."
    );
    both_sides!(
        attraction_after_a_successful_paralysis_check,
        attraction(128, 64, 0),
        ignore_gen3 = "Gen3 checks attraction before paralysis. See docs/regressions.md."
    );
    both_sides!(
        both_paralysis_and_attraction_permit_a_move,
        attraction(0, 64, 2),
        ignore_gen3 = "Gen3 checks attraction before paralysis. See docs/regressions.md."
    );
}

fn both(side: Side, confusion: u8, love: u8, stage: i8) -> Result<()> {
    let user = gender(mon(DODRIO, [SPLASH, SWORDS_DANCE]), side == Player);
    let other = gender(
        mon(SNORLAX, [SPLASH, ATTRACT, CONFUSE_RAY]),
        side == Opponent,
    );
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, ATTRACT)?;
    play(b.rolls([0]).roll_for(CONFUSE, 3), side, SPLASH, CONFUSE_RAY)?;
    let t = play(
        b.rolls([confusion])
            .optional_roll_for("BattleCommand_DamageVariation.loop", 255)
            .optional_rolls([love]),
        side,
        SWORDS_DANCE,
        SPLASH,
    )?;
    assert!(t.before.active(side).confused() && t.before.active(side).attracted());
    assert_eq!(t.messages.has("HurtItselfText"), confusion < 128);
    assert_eq!(
        t.messages.has("InfatuationText"),
        confusion >= 128 && love >= 128
    );
    assert_eq!(t.optional_rolls.len(), usize::from(confusion >= 128));
    assert_eq!(t.after.active(side).stage(Attack), stage);
    Ok(())
}
both_sides!(self_hit_skips_attraction, both(127, 128, 0));
both_sides!(
    attraction_after_a_successful_confusion_check,
    both(128, 128, 0)
);
both_sides!(
    both_confusion_and_attraction_permit_a_move,
    both(128, 127, 2)
);

fn confused(side: Side, roll: u8, left: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH, SWORDS_DANCE]),
        mon(RAICHU, [CONFUSE_RAY, HEADBUTT]).level(35),
    )?;
    let setup = play(
        b.roll_for(CONFUSE, 3).optional_rolls([128]),
        side,
        SPLASH,
        CONFUSE_RAY,
    )?;
    assert_eq!(setup.after.active(side).confusion_turns, 4);
    let t = play(
        b.effect_roll(side.other(), roll)
            .optional_roll_for("BattleCommand_CheckTurn.confused", 0)
            .optional_roll_for("CheckEnemyTurn.confused", 0),
        side,
        SWORDS_DANCE,
        HEADBUTT,
    )?;
    assert_eq!(t.after.active(side).confusion_turns, left);
    assert_eq!(t.messages.has("HurtItselfText"), left == 3);
    Ok(())
}
both_sides!(flinch_stops_the_confusion_timer, confused(0, 4));
both_sides!(no_flinch_allows_the_self_hit, confused(255, 3));

fn flinch(
    side: Side,
    attack: Move,
    roll: u8,
    status: Status,
    left: Status,
    flinched: bool,
) -> Result<()> {
    let supply = if attack == TACKLE {
        item::KINGS_ROCK
    } else {
        item::NO_ITEM
    };
    let mut b = battle(
        side,
        mon(EEVEE, [SWORDS_DANCE]).status(status),
        mon(RAICHU, [attack]).level(35).item(supply),
    )?;
    frozen(&mut b, side, 255)
        .optional_roll_for(EFFECT, roll)
        .optional_roll_for("BattleCommand_HeldFlinch", roll)
        .optional_roll_for("BattleCommand_CheckTurn.no_disabled_move", 0)
        .optional_roll_for("CheckEnemyTurn.no_disabled_move", 0);
    let t = play(&mut b, side, SWORDS_DANCE, attack)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.messages.has("FlinchedText"), flinched);
    assert_eq!(t.after.active(side).status, left);
    assert_eq!(
        t.messages.has("FullyParalyzedText"),
        status == Paralysis && !flinched
    );
    assert_eq!(
        t.after.active(side).stage(Attack),
        if !flinched && left == Healthy { 2 } else { 0 }
    );
    Ok(())
}

both_sides!(
    kings_rock_on_0_with_healthy,
    flinch(TACKLE, 0, Healthy, Healthy, true)
);

both_sides!(
    kings_rock_on_255_with_healthy,
    flinch(TACKLE, 255, Healthy, Healthy, false)
);

both_sides!(
    kings_rock_on_0_with_sleep,
    flinch(TACKLE, 0, Sleep(2), Sleep(1), false)
);

both_sides!(
    kings_rock_on_255_with_sleep,
    flinch(TACKLE, 255, Sleep(2), Sleep(1), false)
);

both_sides!(
    kings_rock_on_0_with_the_wake_turn,
    flinch(TACKLE, 0, Sleep(1), Healthy, true)
);

both_sides!(
    kings_rock_on_255_with_the_wake_turn,
    flinch(TACKLE, 255, Sleep(1), Healthy, false)
);

both_sides!(
    kings_rock_on_0_with_paralysis,
    flinch(TACKLE, 0, Paralysis, Paralysis, true)
);

both_sides!(
    kings_rock_on_255_with_paralysis,
    flinch(TACKLE, 255, Paralysis, Paralysis, false)
);

both_sides!(
    kings_rock_on_0_with_freeze,
    flinch(TACKLE, 0, Freeze, Freeze, false)
);

both_sides!(
    kings_rock_on_255_with_freeze,
    flinch(TACKLE, 255, Freeze, Freeze, false)
);

both_sides!(
    headbutt_on_0_with_healthy,
    flinch(HEADBUTT, 0, Healthy, Healthy, true)
);

both_sides!(
    headbutt_on_255_with_healthy,
    flinch(HEADBUTT, 255, Healthy, Healthy, false)
);

both_sides!(
    headbutt_on_0_with_sleep,
    flinch(HEADBUTT, 0, Sleep(2), Sleep(1), false)
);

both_sides!(
    headbutt_on_255_with_sleep,
    flinch(HEADBUTT, 255, Sleep(2), Sleep(1), false)
);

both_sides!(
    headbutt_on_0_with_the_wake_turn,
    flinch(HEADBUTT, 0, Sleep(1), Healthy, crate::GEN == 3),
    ignore_gen3 = "Gen3 rejects move flinches on sleeping targets. See docs/regressions.md."
);

both_sides!(
    headbutt_on_255_with_the_wake_turn,
    flinch(HEADBUTT, 255, Sleep(1), Healthy, false)
);

both_sides!(
    headbutt_on_0_with_paralysis,
    flinch(HEADBUTT, 0, Paralysis, Paralysis, true)
);

both_sides!(
    headbutt_on_255_with_paralysis,
    flinch(HEADBUTT, 255, Paralysis, Paralysis, false)
);

both_sides!(
    headbutt_on_0_with_freeze,
    flinch(HEADBUTT, 0, Freeze, Freeze, false)
);

both_sides!(
    headbutt_on_255_with_freeze,
    flinch(HEADBUTT, 255, Freeze, Freeze, false)
);

fn sleeping(side: Side, selected: Move, attack: Move, roll: u8, flinched: bool) -> Result<()> {
    let holder = if attack == TACKLE {
        item::KINGS_ROCK
    } else {
        item::NO_ITEM
    };
    let mut b = battle(
        side,
        mon(EEVEE, [selected, SWORDS_DANCE]).status(Sleep(3)),
        mon(RAICHU, [attack]).level(35).item(holder),
    )?;
    let t = play(
        b.optional_roll_for(EFFECT, roll)
            .optional_roll_for("BattleCommand_HeldFlinch", roll),
        side,
        selected,
        attack,
    )?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).status, Sleep(2));
    assert_eq!(t.messages.has("FlinchedText"), flinched);
    assert_eq!(
        t.after.active(side).pp(selected),
        t.before.active(side).pp(selected) - u8::from(!flinched)
    );
    if selected == SNORE {
        assert_eq!(t.hits_by(side).count(), usize::from(!flinched));
    } else {
        assert_eq!(
            t.after.active(side).stage(Attack),
            if flinched { 0 } else { 2 }
        );
    }
    Ok(())
}

both_sides!(
    headbutt_against_snore_on_0,
    sleeping(SNORE, HEADBUTT, 0, crate::GEN == 3),
    ignore_gen3 = "Gen3 rejects move flinches on sleeping targets. See docs/regressions.md."
);

both_sides!(
    headbutt_against_snore_on_255,
    sleeping(SNORE, HEADBUTT, 255, false)
);

both_sides!(
    kings_rock_against_snore_on_0,
    sleeping(SNORE, TACKLE, 0, true)
);

both_sides!(
    kings_rock_against_snore_on_255,
    sleeping(SNORE, TACKLE, 255, false)
);

both_sides!(
    headbutt_against_sleep_talk_on_0,
    sleeping(SLEEP_TALK, HEADBUTT, 0, crate::GEN == 3),
    ignore_gen3 = "Gen3 rejects move flinches on sleeping targets. See docs/regressions.md."
);

both_sides!(
    headbutt_against_sleep_talk_on_255,
    sleeping(SLEEP_TALK, HEADBUTT, 255, false)
);

both_sides!(
    kings_rock_against_sleep_talk_on_0,
    sleeping(SLEEP_TALK, TACKLE, 0, true)
);

both_sides!(
    kings_rock_against_sleep_talk_on_255,
    sleeping(SLEEP_TALK, TACKLE, 255, false)
);
