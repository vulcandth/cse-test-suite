use super::*;
use crate::support::sides::builder;

// Identical defenders keep the damage test independent of target choice.
fn attempt(side: Side, change: Action, slower: bool) -> Result<(Battle, Hit)> {
    let user = mon(RAICHU, [PURSUIT]);
    let team = [mon(EEVEE, [SPLASH, BATON_PASS]), mon(EEVEE, [SPLASH])];
    let mut b = builder(side, user, team)
        .stage(side, Speed, if slower { -4 } else { 0 })
        .start()?;
    assert_eq!(
        b.state().active(side).speed < b.state().active(side.other()).speed,
        slower
    );
    let t = play(&mut b, side, PURSUIT, change)?;
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert_eq!(hit.movement, PURSUIT);
    assert_eq!(hit.user, side);
    assert_eq!(
        t.after.active(side.other()).slot,
        if change == SPLASH.into() { 1 } else { 2 }
    );
    assert_eq!(
        t.after.active(side).pp(PURSUIT),
        t.before.active(side).pp(PURSUIT) - 1
    );
    Ok((b, hit))
}

fn recipient(side: Side, change: Action, slower: bool, slot: u8) -> Result<()> {
    let (b, hit) = attempt(side, change, slower)?;
    assert_eq!(hit.target_slot, slot);
    assert_eq!(
        b.state().active(side.other()).hp,
        if slot == b.state().active(side.other()).slot {
            hit.hp_after
        } else {
            hit.hp_before
        }
    );
    assert_eq!(
        b.party(side.other(), 1)?.hp,
        if slot == 1 {
            hit.hp_after
        } else {
            hit.hp_before
        }
    );
    Ok(())
}

fn strength(side: Side, change: Action, slower: bool, damage: u16) -> Result<()> {
    let (_, hit) = attempt(side, change, slower)?;
    assert_eq!(hit.damage(), damage);
    Ok(())
}

// Level 50 Raichu has 110 Special Attack, Eevee 85 Special Defense.
// At maximum variation, 40 power gives 24 and 80 power gives 47.
both_sides!(
    faster_pursuit_intercepts_a_switch,
    recipient(switch(2), false, 1)
);
both_sides!(
    slower_pursuit_intercepts_a_switch,
    recipient(switch(2), true, 1)
);
both_sides!(
    faster_pursuit_hits_the_passer,
    recipient(BATON_PASS.into(), false, 1)
);
both_sides!(
    slower_pursuit_hits_the_recipient,
    recipient(BATON_PASS.into(), true, 2)
);
both_sides!(
    pursuit_uses_normal_power_without_a_switch,
    strength(SPLASH.into(), false, 24)
);
both_sides!(
    baton_pass_does_not_double_damage,
    strength(BATON_PASS.into(), true, 24),
    ignore_player = "Pursuit doubles damage after the trainer passes. See docs/regressions.md."
);
core_only! {
    both_sides!(switch_bonus_before_the_target_moves, strength(switch(2),false,if crate::GEN==2 {48}else{47}));
}
gen3_only! {
    both_sides!(switch_bonus_before_the_target_moves, strength(switch(2),false,if crate::GEN==2 {48}else{47}), ignore_both = "Gen3 doubles the damage instead of the power. See docs/regressions.md.");
}
core_only! {
    both_sides!(switch_bonus_despite_lower_speed, strength(switch(2),true,if crate::GEN==2 {48}else{47}));
}
gen3_only! {
    both_sides!(switch_bonus_despite_lower_speed, strength(switch(2),true,if crate::GEN==2 {48}else{47}), ignore_both = "Gen3 doubles the damage instead of the power. See docs/regressions.md.");
}

fn accuracy(side: Side, change: Action, strikes: usize) -> Result<()> {
    let mut b = builder(
        side,
        mon(RAICHU, [PURSUIT]),
        [mon(EEVEE, [SPLASH]), mon(EEVEE, [SPLASH])],
    )
    .stage(side, Accuracy, -6)
    .start()?;
    b.optional_rolls([255, 255, 255]);
    let t = play(&mut b, side, PURSUIT, change)?;
    assert_eq!(t.hits.len(), strikes);
    Ok(())
}

both_sides!(
    reduced_accuracy_can_miss_a_stationary_target,
    accuracy(SPLASH.into(), 0)
);
core_only! {
    both_sides!(accuracy_when_the_target_switches, accuracy(switch(2),usize::from(crate::GEN==3)));
}
gen3_only! {
    both_sides!(accuracy_when_the_target_switches, accuracy(switch(2),usize::from(crate::GEN==3)), ignore_both = "Gen3 still checks accuracy on a switch. See docs/regressions.md.");
}

fn status(hp: u16, expected: Status) -> Result<()> {
    let mut b = Battle::new(
        [
            mon(EEVEE, [SPLASH]).status(Status::Poison).hp(hp),
            mon(MEW, [SPLASH]),
        ],
        mon(RAICHU, [PURSUIT]),
    )?;
    let t = b.turn(switch(2), PURSUIT)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].target_slot, 1);
    assert_eq!(t.after.player.slot, 2);
    let outgoing = b.party(Player, 1)?;
    assert_eq!(outgoing.hp, hp - 48);
    assert_eq!(outgoing.status, expected);
    Ok(())
}

#[test]
fn pursuit_knockout_clears_the_outgoing_status() -> Result<()> {
    status(48, Status::Healthy)
}

#[test]
fn surviving_pursuit_at_one_hp_keeps_the_status() -> Result<()> {
    status(49, Status::Poison)
}

both_sides!(
    slow_pursuit_uses_normal_power_without_a_switch,
    strength(SPLASH.into(), true, 24)
);
both_sides!(
    faster_pursuit_hits_before_baton_pass,
    strength(BATON_PASS.into(), false, 24)
);
