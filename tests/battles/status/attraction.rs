use super::*;

fn pair(side: Side, target: Mon, user: Mon, expected: bool) -> Result<()> {
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, SPLASH, ATTRACT)?;
    assert_eq!(t.after.active(side).attracted(), expected);
    assert_eq!(t.messages.has("FellInLoveText"), expected);
    Ok(())
}
both_sides!(
    attract_works_on_a_female,
    pair(
        gender(mon(RAICHU, [SPLASH]), true),
        mon(PIKACHU, [ATTRACT]),
        true
    ),
    ignore_gen3_opponent =
        "Gen3 consults an incomplete temporary gender record. See docs/regressions.md."
);
both_sides!(
    attract_works_on_a_male,
    pair(
        mon(RAICHU, [SPLASH]),
        gender(mon(PIKACHU, [ATTRACT]), true),
        true
    ),
    ignore_gen3_player =
        "Gen3 consults an incomplete temporary gender record. See docs/regressions.md."
);
both_sides!(
    two_males_cannot_attract,
    pair(mon(RAICHU, [SPLASH]), mon(PIKACHU, [ATTRACT]), false)
);
both_sides!(
    two_females_cannot_attract,
    pair(
        gender(mon(RAICHU, [SPLASH]), true),
        gender(mon(PIKACHU, [ATTRACT]), true),
        false
    ),
    ignore_gen3 = "Gen3 consults an incomplete temporary gender record. See docs/regressions.md."
);
both_sides!(
    genderless_target,
    pair(
        mon(MEW, [SPLASH]),
        gender(mon(PIKACHU, [ATTRACT]), true),
        false
    )
);
both_sides!(
    genderless_user,
    pair(
        gender(mon(RAICHU, [SPLASH]), true),
        mon(MEW, [ATTRACT]),
        false
    )
);

// Keep gender fixed by console when mirroring the turn. Test each
// gender combination independently above.
fn barrier(side: Side, setup: Move, expected: bool) -> Result<()> {
    let target = gender(mon(RAICHU, [setup]), side == Player);
    let user = gender(mon(PIKACHU, [ATTRACT]), side == Opponent);
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, setup, ATTRACT)?;
    assert_eq!(t.first, side);
    let active = t.after.active(side);
    assert_eq!(active.behind_substitute(), setup == SUBSTITUTE);
    assert_eq!(active.safeguard > 0, setup == SAFEGUARD);
    assert_eq!(active.attracted(), expected);
    Ok(())
}
both_sides!(substitute_permits_attraction, barrier(SUBSTITUTE, true));
both_sides!(safeguard_permits_attraction, barrier(SAFEGUARD, true));
both_sides!(protect_stops_attraction, barrier(PROTECT, false));
both_sides!(splash_permits_attraction, barrier(SPLASH, true));

fn act(side: Side, byte: u8, stage: i8) -> Result<()> {
    let target = gender(mon(RAICHU, [SPLASH, SWORDS_DANCE]), side == Player);
    let user = gender(mon(PIKACHU, [ATTRACT, SPLASH]), side == Opponent);
    let mut b = battle(side, target, user)?;
    play(&mut b, side, SPLASH, ATTRACT)?;
    let t = play(b.rolls([byte]), side, SWORDS_DANCE, SPLASH)?;
    assert!(t.before.active(side).attracted());
    assert!(t.after.active(side).attracted());
    t.messages.assert_has("InLoveWithText");
    assert_eq!(t.messages.has("InfatuationText"), stage == 0);
    assert_eq!(t.after.active(side).stage(Attack), stage);
    assert_eq!(
        t.after.active(side).pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - u8::from(stage != 0)
    );
    Ok(())
}
both_sides!(love_allows_the_move_on_0, act(0, 2));
both_sides!(love_allows_the_move_on_127, act(127, 2));
both_sides!(love_stops_the_move_on_128, act(128, 0));
both_sides!(love_stops_the_move_on_255, act(255, 0));

fn leaves(side: Side, switch_user: bool, switch_target: bool) -> Result<()> {
    let target = gender(mon(RAICHU, [SPLASH]), side == Player);
    let user = gender(mon(PIKACHU, [ATTRACT, SPLASH]), side == Opponent);
    let mut b = battle(
        side,
        [target, mon(EEVEE, [SPLASH])],
        [user, mon(EEVEE, [SPLASH])],
    )?;
    let t = play(&mut b, side, SPLASH, ATTRACT)?;
    assert!(t.after.active(side).attracted());
    let action = |swap| if swap { switch(2) } else { SPLASH.into() };
    let t = play(&mut b, side, action(switch_target), action(switch_user))?;
    assert_eq!(
        t.after.active(side).attracted(),
        !switch_user && !switch_target
    );
    Ok(())
}
both_sides!(attraction_ends_when_the_source_leaves, leaves(true, false));
both_sides!(attraction_ends_when_the_target_leaves, leaves(false, true));
both_sides!(attraction_continues_while_both_stay, leaves(false, false));

both_sides!(
    fixed_female_target,
    pair(mon(NIDORINA, [SPLASH]), mon(NIDORAN_M, [ATTRACT]), true)
);
both_sides!(
    fixed_male_target,
    pair(mon(NIDORINO, [SPLASH]), mon(NIDORAN_F, [ATTRACT]), true)
);
both_sides!(
    two_fixed_females,
    pair(mon(NIDORINA, [SPLASH]), mon(NIDORAN_F, [ATTRACT]), false)
);
both_sides!(
    two_fixed_males,
    pair(mon(NIDORINO, [SPLASH]), mon(NIDORAN_M, [ATTRACT]), false)
);
gen3_only! {
    fn stored(side: Side, female: bool) -> Result<()> {
        let member = mon(PIKACHU, [SPLASH]).female(female);
        let mut b = battle(side, member, mon(RAICHU, [ATTRACT]).female(true))?;
        let (active, party) = if side == Player {
            ("wBattleMonGender", "wPartyMon1Gender")
        } else {
            ("wEnemyMonGender", "wOTPartyMon1Gender")
        };
        for label in [active, party] {
            assert_eq!(b.emulator().byte(label)? & 128 != 0, female);
        }
        play(&mut b, side, SPLASH, ATTRACT)?;
        for label in [active, party] {
            assert_eq!(b.emulator().byte(label)? & 128 != 0, female);
        }
        Ok(())
    }
    both_sides!(attract_preserves_a_female_record, stored(true));
    both_sides!(attract_preserves_a_male_record, stored(false));
}
