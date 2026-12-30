use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn flinch_item(side: Side, roll: u8, flinch: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(RAICHU, [TACKLE]).item(item::KINGS_ROCK),
        mon(EEVEE, [SWORDS_DANCE]),
    )?;
    let t = play(
        b.roll_for("BattleCommand_HeldFlinch", roll),
        side,
        TACKLE,
        SWORDS_DANCE,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 1);
    held(&b, side, item::KINGS_ROCK)?;
    assert_eq!(
        t.after.active(side.other()).stage(Attack),
        if flinch { 0 } else { 2 }
    );
    Ok(())
}
both_sides!(tackle_can_flinch, flinch_item(0, true));
both_sides!(tackle_causes_a_flinch_on_roll_24, flinch_item(24, true));
both_sides!(
    roll_26_flinches_only_on_core,
    flinch_item(26, crate::GEN == 2),
    ignore_gen3 = "King's Rock still activates on 30 of 256 rolls. See docs/regressions.md."
);
both_sides!(
    roll_29_flinches_only_on_core,
    flinch_item(29, crate::GEN == 2),
    ignore_gen3 = "King's Rock still activates on 30 of 256 rolls. See docs/regressions.md."
);
both_sides!(no_flinch_on_roll_30, flinch_item(30, false));

fn bite(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(RAICHU, [BITE]).item(item::KINGS_ROCK),
        mon(EEVEE, [SWORDS_DANCE]),
    )?;
    let t = play(
        b.critical_roll(side, 255)
            .damage_roll(side, 255)
            .effect_roll(side, 255)
            .optional_rolls([0]),
        side,
        BITE,
        SWORDS_DANCE,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side.other()).stage(Attack), 2);
    Ok(())
}
both_sides!(no_second_flinch_chance_for_bite, bite());
