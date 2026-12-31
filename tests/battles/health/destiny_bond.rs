use super::*;
use item::{FOCUS_BAND, NO_ITEM};

fn finish(t: &Turn, side: Side, taken: bool) {
    assert_eq!(t.after.active(side).hp, 0);
    assert_eq!(t.after.active(side.other()).hp == 0, taken);
    assert_eq!(t.messages.contains("TookDownWithItText"), taken);
}

fn direct(side: Side, action: Move, attack: Move, item: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [action]).hp(1),
        mon(SNORLAX, [attack]).item(item),
    )?;
    let t = play(
        b.optional_roll_for("BattleCommand_ApplyDamage.focus_band", 0),
        side,
        action,
        attack,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), 1);
    let multihit = attack == DOUBLE_KICK && crate::GEN == 3;
    finish(&t, side, action == DESTINY_BOND && !multihit);
    Ok(())
}
both_sides!(
    destiny_bond_against_tackle_no_item,
    direct(DESTINY_BOND, TACKLE, NO_ITEM)
);
both_sides!(
    destiny_bond_against_tackle_focus_band,
    direct(DESTINY_BOND, TACKLE, FOCUS_BAND)
);
both_sides!(
    splash_against_tackle_no_item,
    direct(SPLASH, TACKLE, NO_ITEM)
);
both_sides!(
    splash_against_tackle_focus_band,
    direct(SPLASH, TACKLE, FOCUS_BAND)
);
both_sides!(
    destiny_bond_against_water_gun_no_item,
    direct(DESTINY_BOND, WATER_GUN, NO_ITEM)
);
both_sides!(
    destiny_bond_against_water_gun_focus_band,
    direct(DESTINY_BOND, WATER_GUN, FOCUS_BAND)
);
both_sides!(
    splash_against_water_gun_no_item,
    direct(SPLASH, WATER_GUN, NO_ITEM)
);
both_sides!(
    splash_against_water_gun_focus_band,
    direct(SPLASH, WATER_GUN, FOCUS_BAND)
);
both_sides!(
    destiny_bond_against_double_kick_no_item,
    direct(DESTINY_BOND, DOUBLE_KICK, NO_ITEM),
    ignore_gen3 =
        "Gen3 still triggers Destiny Bond on Double Kick. See docs/regressions.md."
);
both_sides!(
    destiny_bond_against_double_kick_focus_band,
    direct(DESTINY_BOND, DOUBLE_KICK, FOCUS_BAND),
    ignore_gen3 =
        "Gen3 still triggers Destiny Bond on Double Kick. See docs/regressions.md."
);
both_sides!(
    splash_against_double_kick_no_item,
    direct(SPLASH, DOUBLE_KICK, NO_ITEM)
);
both_sides!(
    splash_against_double_kick_focus_band,
    direct(SPLASH, DOUBLE_KICK, FOCUS_BAND)
);
both_sides!(
    destiny_bond_against_dragon_rage_no_item,
    direct(DESTINY_BOND, DRAGON_RAGE, NO_ITEM)
);
both_sides!(
    destiny_bond_against_dragon_rage_focus_band,
    direct(DESTINY_BOND, DRAGON_RAGE, FOCUS_BAND)
);
both_sides!(
    splash_against_dragon_rage_no_item,
    direct(SPLASH, DRAGON_RAGE, NO_ITEM)
);
both_sides!(
    splash_against_dragon_rage_focus_band,
    direct(SPLASH, DRAGON_RAGE, FOCUS_BAND)
);

// In Gen II the opponent's action can expire an earlier bond.
// Using it last keeps the bond through the next opponent action.
fn activation(side: Side, first: bool, sequence: &[Move]) -> Result<()> {
    let user = if first { JOLTEON } else { SNORLAX };
    let mut b = battle(side, mon(user, [DESTINY_BOND, SPLASH]), mon(MEW, [SPLASH]))?;
    for &action in sequence {
        let t = play(&mut b, side, action, SPLASH)?;
        assert_eq!(t.first == side, first);
        let active = action == DESTINY_BOND;
        assert_eq!(t.messages.contains("DestinyBondEffectText"), active);
        assert_eq!(
            t.after.active(side).destiny_bond(),
            active && (!first || crate::GEN == 3)
        );
    }
    Ok(())
}
both_sides!(first_use_activates, activation(false, &[DESTINY_BOND]));
both_sides!(
    second_use_activates,
    activation(false, &[DESTINY_BOND, DESTINY_BOND])
);
both_sides!(
    third_use_activates,
    activation(false, &[DESTINY_BOND, DESTINY_BOND, DESTINY_BOND])
);
both_sides!(
    another_action_clears_the_bond,
    activation(false, &[DESTINY_BOND, SPLASH])
);
both_sides!(
    a_new_bond_after_splash,
    activation(false, &[DESTINY_BOND, SPLASH, DESTINY_BOND])
);
both_sides!(
    an_opponents_action_expires_a_faster_bond_only_on_core,
    activation(true, &[DESTINY_BOND]),
    ignore_gen3 = "Gen3 clears Destiny Bond after the other side acts. See docs/regressions.md."
);

fn window(
    side: Side,
    first: Move,
    second: Move,
    attack: Move,
    fast: bool,
    expected: bool,
) -> Result<()> {
    let user = if fast { JOLTEON } else { SNORLAX };
    let mut b = battle(
        side,
        mon(user, [DESTINY_BOND, SPLASH]).hp(1),
        mon(MEW, [SPLASH, attack]),
    )?;
    let start = play(&mut b, side, first, SPLASH)?;
    assert_eq!(start.first == side, fast);
    let t = play(&mut b, side, second, attack)?;
    assert_eq!(t.first == side, fast && attack != QUICK_ATTACK);
    finish(&t, side, expected);
    Ok(())
}
both_sides!(
    faster_attack_triggers_a_late_bond,
    window(DESTINY_BOND, SPLASH, TACKLE, false, true)
);
both_sides!(
    faster_attack_prevents_first_bond,
    window(SPLASH, DESTINY_BOND, TACKLE, false, false)
);
both_sides!(
    slower_attack_misses_previous_bond,
    window(DESTINY_BOND, SPLASH, TACKLE, true, false)
);
both_sides!(
    slower_attack_triggers_new_bond,
    window(SPLASH, DESTINY_BOND, TACKLE, true, true)
);
both_sides!(
    slower_attack_triggers_second_bond,
    window(DESTINY_BOND, DESTINY_BOND, TACKLE, true, true)
);
both_sides!(
    old_bond_applies_before_another_attempt,
    window(DESTINY_BOND, DESTINY_BOND, TACKLE, false, true)
);
both_sides!(
    priority_attack_after_early_bond,
    window(DESTINY_BOND, SPLASH, QUICK_ATTACK, true, crate::GEN == 3),
    ignore_gen3 = "Gen3 clears Destiny Bond after the other side acts. See docs/regressions.md."
);
both_sides!(
    priority_attack_without_a_bond,
    window(SPLASH, SPLASH, QUICK_ATTACK, true, false)
);
both_sides!(
    priority_attack_after_late_bond,
    window(DESTINY_BOND, SPLASH, QUICK_ATTACK, false, true)
);

fn shield(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [DESTINY_BOND, SPLASH]).hp(1),
        mon(SNORLAX, [SUBSTITUTE, SPLASH, TACKLE]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, DESTINY_BOND, TACKLE)?;
    assert_eq!(
        t.before.active(side.other()).behind_substitute(),
        setup == SUBSTITUTE
    );
    finish(&t, side, true);
    Ok(())
}
both_sides!(substitute_does_not_save_the_attacker, shield(SUBSTITUTE));
both_sides!(exposed_attacker_also_faints, shield(SPLASH));

fn withdraw(side: Side, action: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(SNORLAX, [action]), mon(EEVEE, [SPLASH]).hp(1)],
        mon(MEW, [SPLASH, TACKLE]),
    )?;
    let start = play(&mut b, side, action, SPLASH)?;
    assert_eq!(
        start.after.active(side).destiny_bond(),
        action == DESTINY_BOND
    );
    let t = play(&mut b, side, switch(2), TACKLE)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].target_slot, 2);
    assert_eq!(t.hits[0].hp_after, 0);
    assert_eq!(
        t.after.active(side.other()).hp,
        t.before.active(side.other()).hp
    );
    assert_eq!(t.after.active(side).slot, 1);
    assert!(!t.after.active(side).destiny_bond());
    Ok(())
}
both_sides!(switch_ends_the_bond, withdraw(DESTINY_BOND));
both_sides!(switch_without_a_bond, withdraw(SPLASH));

fn paralyzed(side: Side, roll: u8, active: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [DESTINY_BOND]).status(Status::Paralysis),
        mon(MEW, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, DESTINY_BOND, SPLASH)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side).destiny_bond(), active);
    assert_eq!(t.messages.contains("DestinyBondEffectText"), active);
    Ok(())
}
both_sides!(full_paralysis_prevents_activation, paralyzed(0, false));
both_sides!(no_full_paralysis_allows_activation, paralyzed(255, true));

fn residual(side: Side, status: Status, attack: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [DESTINY_BOND]).hp(1).status(status),
        mon(MEW, [attack]),
    )?;
    let t = play(&mut b, side, DESTINY_BOND, attack)?;
    t.messages.assert_contains("DestinyBondEffectText");
    assert!(t.hits.is_empty());
    finish(&t, side, false);
    Ok(())
}
both_sides!(poison_cannot_trigger_bond, residual(Status::Poison, SPLASH));
both_sides!(burn_cannot_trigger_bond, residual(Status::Burn, SPLASH));
both_sides!(
    seed_cannot_trigger_bond,
    residual(Status::Healthy, LEECH_SEED)
);
both_sides!(
    sandstorm_cannot_trigger_bond,
    residual(Status::Healthy, SANDSTORM)
);
gen3_only! {
    both_sides!(hail_cannot_trigger_bond, residual(Status::Healthy, HAIL));
}

fn final_strike(side: Side, action: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [action]).hp(32),
        mon(SNORLAX, [DOUBLE_KICK]),
    )?;
    let t = play(&mut b, side, action, DOUBLE_KICK)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 2);
    assert!(t.hits[0].hp_after > 0);
    assert_eq!(t.hits[1].hp_after, 0);
    // Gen III clears the trigger before each hit, including the last one.
    finish(&t, side, action == DESTINY_BOND && crate::GEN == 2);
    Ok(())
}
both_sides!(
    double_kick_last_hit_bond,
    final_strike(DESTINY_BOND),
    ignore_gen3 = "Gen3 still triggers Destiny Bond on Double Kick. See docs/regressions.md."
);
both_sides!(double_kick_last_hit_no_bond, final_strike(SPLASH));
