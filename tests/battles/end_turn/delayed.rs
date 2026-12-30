use super::*;
fn delay(side: Side, attack: Move, turn: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [attack, SPLASH]), mon(MEW, [SPLASH]))?;
    let mut t = play(&mut b, side, attack, SPLASH)?;
    for _ in 1..turn {
        t = play(&mut b, side, SPLASH, SPLASH)?;
    }
    let hit = t.hits_by(side).next();
    let loss = hit.map_or(0, Hit::damage);
    let expected = if turn < 3 {
        0
    } else if attack == FUTURE_SIGHT {
        37
    } else {
        54
    };
    assert_eq!(loss, expected);
    Ok(())
}
both_sides!(future_sight_turn_1, delay(FUTURE_SIGHT, 1));
both_sides!(future_sight_turn_2, delay(FUTURE_SIGHT, 2));
both_sides!(future_sight_turn_3, delay(FUTURE_SIGHT, 3));
gen3_only! {
    both_sides!(
        doom_desire_turn_1,
        delay(DOOM_DESIRE, 1),
        ignore_gen3 = "Doom Desire hits on the first turn. See docs/regressions.md."
    );
    both_sides!(doom_desire_turn_2, delay(DOOM_DESIRE, 2));
    both_sides!(
        doom_desire_turn_3,
        delay(DOOM_DESIRE, 3),
        ignore_gen3 = "Doom Desire hits on the first turn. See docs/regressions.md."
    );
}
