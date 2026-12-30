use super::*;
use item::{FOCUS_BAND, NO_ITEM};

fn used(t: &Turn, side: Side, hit: bool) {
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.active(side).hp, 0);
    assert_eq!(
        t.after.outcome,
        if side == Player {
            Outcome::Lost
        } else {
            Outcome::Won
        }
    );
}
fn cost(
    side: Side,
    movement: Move,
    species: Species,
    response: Move,
    item: Item,
    hit: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).level(25).item(item),
        mon(species, [response]),
    )?;
    let t = play(
        b.optional_roll_for("BattleCommand_ApplyDamage.focus_band", 0),
        side,
        movement,
        response,
    )?;
    used(&t, side, hit);
    assert!(t.after.active(side.other()).hp > 0);
    assert_eq!(t.after.active(side).item, item);
    Ok(())
}
fn aim(side: Side, movement: Move, roll: u8, hit: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [movement]).level(25), mon(SNORLAX, [SPLASH]))
        .stage(side, Accuracy, -1)
        .start()?;
    let t = play(b.accuracy_roll(side, roll), side, movement, SPLASH)?;
    used(&t, side, hit);
    Ok(())
}
fn cover(side: Side, movement: Move, level: u8, broken: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement, SPLASH]).level(level),
        mon(SNORLAX, [SPLASH, SUBSTITUTE]),
    )?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    used(&t, side, true);
    assert!(t.hits[0].hit_substitute);
    assert_eq!(t.hits[0].substitute_after == 0, broken);
    assert_eq!(t.hits[0].damage(), 0);
    Ok(())
}
fn paralysis(side: Side, movement: Move, roll: u8, success: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).level(25).status(Status::Paralysis),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, movement, SPLASH)?;
    if success {
        used(&t, side, true);
    } else {
        assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
        assert_eq!(
            t.after.active(side).pp(movement),
            t.before.active(side).pp(movement)
        );
        assert!(t.hits.is_empty());
    }
    Ok(())
}
both_sides!(
    selfdestruct_hit,
    cost(SELFDESTRUCT, SNORLAX, SPLASH, NO_ITEM, true)
);
both_sides!(
    selfdestruct_immune,
    cost(SELFDESTRUCT, GENGAR, SPLASH, NO_ITEM, false)
);
both_sides!(
    selfdestruct_protect,
    cost(SELFDESTRUCT, SNORLAX, PROTECT, NO_ITEM, false)
);
both_sides!(
    selfdestruct_detect,
    cost(SELFDESTRUCT, SNORLAX, DETECT, NO_ITEM, false)
);
both_sides!(
    selfdestruct_endure,
    cost(SELFDESTRUCT, SNORLAX, ENDURE, NO_ITEM, true)
);
both_sides!(
    selfdestruct_focus_band,
    cost(SELFDESTRUCT, SNORLAX, SPLASH, FOCUS_BAND, true)
);
both_sides!(selfdestruct_miss, aim(SELFDESTRUCT, 255, false));
both_sides!(
    selfdestruct_hit_after_accuracy_drop,
    aim(SELFDESTRUCT, 0, true)
);
both_sides!(
    selfdestruct_breaks_substitute,
    cover(SELFDESTRUCT, 25, true)
);
both_sides!(
    selfdestruct_leaves_substitute_intact,
    cover(SELFDESTRUCT, 10, false)
);
both_sides!(
    selfdestruct_full_paralysis,
    paralysis(SELFDESTRUCT, 0, false)
);
both_sides!(
    selfdestruct_no_full_paralysis,
    paralysis(SELFDESTRUCT, 255, true)
);
both_sides!(
    explosion_hit,
    cost(EXPLOSION, SNORLAX, SPLASH, NO_ITEM, true)
);
both_sides!(
    explosion_immune,
    cost(EXPLOSION, GENGAR, SPLASH, NO_ITEM, false)
);
both_sides!(
    explosion_protect,
    cost(EXPLOSION, SNORLAX, PROTECT, NO_ITEM, false)
);
both_sides!(
    explosion_detect,
    cost(EXPLOSION, SNORLAX, DETECT, NO_ITEM, false)
);
both_sides!(
    explosion_endure,
    cost(EXPLOSION, SNORLAX, ENDURE, NO_ITEM, true)
);
both_sides!(
    explosion_focus_band,
    cost(EXPLOSION, SNORLAX, SPLASH, FOCUS_BAND, true)
);
both_sides!(explosion_miss, aim(EXPLOSION, 255, false));
both_sides!(explosion_hit_after_accuracy_drop, aim(EXPLOSION, 0, true));
both_sides!(explosion_breaks_substitute, cover(EXPLOSION, 25, true));
both_sides!(
    explosion_leaves_substitute_intact,
    cover(EXPLOSION, 10, false)
);
both_sides!(explosion_full_paralysis, paralysis(EXPLOSION, 0, false));
both_sides!(explosion_no_full_paralysis, paralysis(EXPLOSION, 255, true));
