use super::*;
use item::{BERRY, GOLD_BERRY, NO_ITEM};

fn cost(side: Side, start: u16, item: Item, expected: u16, consumed: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(GASTLY, [CURSE]).hp(start).item(item),
        mon(MEW, [SPLASH]),
    )?;
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.before.active(side).max_hp, 105);
    assert!(t.hits.is_empty());
    let a = t.after.active(side);
    assert_eq!(a.hp, expected);
    assert_eq!(a.item, if consumed { NO_ITEM } else { item });
    assert!(t.after.active(side.other()).cursed());
    Ok(())
}
both_sides!(no_item_at_105_hp, cost(105, NO_ITEM, 53, false));
both_sides!(no_item_at_104_hp, cost(104, NO_ITEM, 52, false));
both_sides!(no_item_at_53_hp, cost(53, NO_ITEM, 1, false));
both_sides!(no_item_at_52_hp, cost(52, NO_ITEM, 0, false));
both_sides!(no_item_at_51_hp, cost(51, NO_ITEM, 0, false));
both_sides!(no_item_at_1_hp, cost(1, NO_ITEM, 0, false));
both_sides!(berry_at_105_hp, cost(105, BERRY, 53, false));
both_sides!(berry_at_104_hp, cost(104, BERRY, 62, true));
both_sides!(berry_at_53_hp, cost(53, BERRY, 11, true));
both_sides!(berry_at_52_hp, cost(52, BERRY, 0, false));
both_sides!(berry_at_51_hp, cost(51, BERRY, 0, false));
both_sides!(berry_at_1_hp, cost(1, BERRY, 0, false));
both_sides!(gold_berry_at_105_hp, cost(105, GOLD_BERRY, 53, false));
both_sides!(gold_berry_at_104_hp, cost(104, GOLD_BERRY, 82, true));
both_sides!(gold_berry_at_53_hp, cost(53, GOLD_BERRY, 31, true));
both_sides!(gold_berry_at_52_hp, cost(52, GOLD_BERRY, 0, false));
both_sides!(gold_berry_at_51_hp, cost(51, GOLD_BERRY, 0, false));
both_sides!(gold_berry_at_1_hp, cost(1, GOLD_BERRY, 0, false));

fn barrier(side: Side, setup: Move, applies: bool) -> Result<()> {
    let mut b = battle(side, mon(GASTLY, [CURSE]), mon(MEW, [setup]))?;
    let t = play(&mut b, side, CURSE, setup)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side.other()).cursed(), applies);
    assert_eq!(t.after.active(side).hp, if applies { 53 } else { 105 });
    Ok(())
}
both_sides!(protect_does_not_block_a_ghost_curse, barrier(PROTECT, true));
both_sides!(detect_does_not_block_a_ghost_curse, barrier(DETECT, true));
both_sides!(substitute_blocks_a_ghost_curse, barrier(SUBSTITUTE, false));
both_sides!(dig_avoids_a_ghost_curse, barrier(DIG, false));
both_sides!(fly_avoids_a_ghost_curse, barrier(FLY, false));
both_sides!(a_visible_target_is_cursed, barrier(SPLASH, true));

fn repeat(side: Side, first: Move) -> Result<()> {
    let mut b = battle(side, mon(GASTLY, [CURSE, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    let start = play(&mut b, side, first, SPLASH)?;
    assert_eq!(start.first, side);
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert!(t.after.active(side.other()).cursed());
    assert_eq!(t.after.active(side).hp, 53);
    assert_eq!(
        t.before.active(side).hp - t.after.active(side).hp,
        if first == CURSE { 0 } else { 52 }
    );
    assert_eq!(
        t.before.active(side.other()).hp - t.after.active(side.other()).hp,
        58
    );
    Ok(())
}
both_sides!(a_second_curse_does_not_cost_hp, repeat(CURSE));
both_sides!(a_first_curse_on_turn_two_costs_hp, repeat(SPLASH));

fn change(side: Side, setup: Move) -> Result<()> {
    // Shadow Ball supplies the only non-Normal, non-Curse type.
    let mut b = battle(
        side,
        mon(PORYGON, [SHADOW_BALL, CONVERSION, CURSE, SPLASH]),
        mon(MEW, [SPLASH]),
    )?;
    let first = play(
        b.optional_roll_for("BattleCommand_Conversion.loop3", 0),
        side,
        setup,
        SPLASH,
    )?;
    let ghost = setup == CONVERSION;
    assert_eq!(
        first.after.active(side).types.contains(&types::GHOST),
        ghost
    );
    let t = play(&mut b, side, CURSE, SPLASH)?;
    assert_eq!(t.after.active(side).stage(Attack), i8::from(!ghost));
    assert_eq!(t.after.active(side.other()).cursed(), ghost);
    Ok(())
}
both_sides!(conversion_to_ghost_changes_curse, change(CONVERSION));
both_sides!(a_normal_user_gains_attack, change(SPLASH));

fn stats(side: Side, stages: [i8; 3], expected: [i8; 3]) -> Result<()> {
    let mut b = builder(side, mon(EEVEE, [CURSE]), mon(MEW, [SPLASH]))
        .stage(side, Attack, stages[0])
        .stage(side, Defense, stages[1])
        .stage(side, Speed, stages[2])
        .start()?;
    let t = play(&mut b, side, CURSE, SPLASH)?;
    let a = t.after.active(side);
    assert_eq!(a.hp, t.before.active(side).hp);
    assert!(!t.after.active(side.other()).cursed());
    assert_eq!(
        [a.stage(Attack), a.stage(Defense), a.stage(Speed)],
        expected
    );
    Ok(())
}
both_sides!(all_three_stats_change, stats([0, 0, 0], [1, 1, -1]));
both_sides!(attack_stops_at_six, stats([6, 0, 0], [6, 1, -1]));
both_sides!(defense_stops_at_six, stats([0, 6, 0], [1, 6, -1]));
both_sides!(boosts_work_at_minimum_speed, stats([0, 0, -6], [1, 1, -6]));
both_sides!(
    speed_alone_changes_only_in_gen3,
    stats([6, 6, 0], [6, 6, if crate::GEN == 2 { 0 } else { -1 }]),
    ignore_gen3 = "Gen3 Curse fails when only Speed can change. See docs/regressions.md."
);
both_sides!(all_three_limits_stop_changes, stats([6, 6, -6], [6, 6, -6]));
