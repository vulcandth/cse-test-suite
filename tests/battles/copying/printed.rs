//! Gen3 tracks three histories. Sketch uses the last announcement, Mimic
//! uses the selected move and counterattacks have their own slot.
use super::*;

fn history(b: &Battle, side: Side) -> Result<[Move; 3]> {
    let e = b.emulator();
    let who = if side == Player { "Player" } else { "Enemy" };
    let read = |field: &str| match e.byte(&format!("wLast{who}{field}Move"))? {
        0 => Ok(NO_MOVE),
        id => e.move_from_id(id),
    };
    Ok([read("")?, read("Printed")?, read("Counter")?])
}

fn charge(side: Side, movement: Move, previous: Move) -> Result<()> {
    let user = mon(JOLTEON, [movement, GROWL, SUBSTITUTE]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    if previous != NO_MOVE {
        play(&mut b, side, previous, SPLASH)?;
        assert_eq!(history(&b, side)?, [previous; 3]);
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.after.active(side).charging());
    assert_eq!(history(&b, side)?, [movement, previous, movement]);
    assert_eq!(history(&b, side.other())?, [SPLASH; 3]);

    let t = play(&mut b, side, Continue, SPLASH)?;
    assert!(!t.after.active(side).charging());
    assert_eq!(history(&b, side)?, [movement; 3]);
    assert_eq!(history(&b, side.other())?, [SPLASH; 3]);
    Ok(())
}

both_sides!(
    first_solarbeam_waits_for_release,
    charge(SOLARBEAM, NO_MOVE)
);
both_sides!(solarbeam_after_growl, charge(SOLARBEAM, GROWL));
both_sides!(solarbeam_behind_substitute, charge(SOLARBEAM, SUBSTITUTE));
both_sides!(sky_attack_behind_substitute, charge(SKY_ATTACK, SUBSTITUTE));
both_sides!(skull_bash_after_growl, charge(SKULL_BASH, GROWL));
both_sides!(razor_wind_after_growl, charge(RAZOR_WIND, GROWL));
both_sides!(fly_after_growl, charge(FLY, GROWL));
both_sides!(dig_after_growl, charge(DIG, GROWL));
both_sides!(dive_after_growl, charge(DIVE, GROWL));

fn failed_call(side: Side, movement: Move) -> Result<()> {
    // Move first so Mirror Move has no incoming move. Sleep Talk is used awake.
    let mut b = battle(side, mon(JOLTEON, [movement]), mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(history(&b, side)?, [movement, movement, NO_MOVE]);
    assert_eq!(history(&b, side.other())?, [SPLASH; 3]);
    Ok(())
}
both_sides!(mirror_move_without_a_target, failed_call(MIRROR_MOVE));
both_sides!(sleep_talk_while_awake, failed_call(SLEEP_TALK));

fn no_reserve(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [GROWL, BATON_PASS]), mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, GROWL, SPLASH)?;
    assert_eq!(history(&b, side)?, [GROWL; 3]);
    let t = play(&mut b, side, BATON_PASS, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 1);
    assert_eq!(history(&b, side)?, [GROWL, BATON_PASS, GROWL]);
    Ok(())
}
both_sides!(
    failed_baton_pass_only_changes_the_announcement,
    no_reserve()
);

fn recall(side: Side, action: Action, printed: Move) -> Result<()> {
    let member = mon(MEW, [GROWL, BATON_PASS]);
    let mut b = battle(side, [member.clone(), member], mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, GROWL, SPLASH)?;
    assert_eq!(history(&b, side)?, [GROWL; 3]);
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(history(&b, side)?, [NO_MOVE, printed, NO_MOVE]);
    assert_eq!(history(&b, side.other())?, [SPLASH; 3]);
    Ok(())
}
both_sides!(
    normal_switch_clears_the_announcement,
    recall(switch(2), NO_MOVE)
);
both_sides!(
    baton_pass_leaves_its_announcement,
    recall(BATON_PASS.into(), BATON_PASS)
);
