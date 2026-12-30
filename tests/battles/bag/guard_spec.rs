use crate::support::prelude::*;

#[test]
fn prevents_growl_on_the_turn_of_use() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [GROWL]))
        .bag([(item::GUARD_SPEC, 1)])
        .start()?;
    b.turn(use_item(item::GUARD_SPEC), GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_works_without_the_guard() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]), mon(SNORLAX, [GROWL]))?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn a_second_use_fails_while_the_guard_is_active() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .bag([(item::GUARD_SPEC, 2)])
        .start()?;
    b.turn(use_item(item::GUARD_SPEC), SPLASH)?;
    b.expect_refusal(use_item(item::GUARD_SPEC))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::GUARD_SPEC)?, 1);
    Ok(())
}

fn switch_control(change: bool, stage: i8) -> Result<()> {
    let mut b = Battle::builder(
        [mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [SPLASH, GROWL]),
    )
    .bag([(item::GUARD_SPEC, 1)])
    .start()?;
    b.turn(use_item(item::GUARD_SPEC), SPLASH)?;
    let choice = if change { switch(2) } else { SPLASH.into() };
    b.turn(choice, GROWL)?;
    assert_eq!(b.player().stage(Attack), stage);
    Ok(())
}

gen3_regression! {
    "Guard Spec. remains personal. See docs/regressions.md.",
    #[test]
    fn a_switch_keeps_the_guard_only_in_gen3() -> Result<()> {
        switch_control(true, if crate::GEN == 2 { -1 } else { 0 })
    }
}

#[test]
fn staying_in_keeps_the_guard() -> Result<()> {
    switch_control(false, 0)
}

fn duration(turn: u8, stage: i8) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH, GROWL]))
        .bag([(item::GUARD_SPEC, 1)])
        .start()?;
    b.turn(use_item(item::GUARD_SPEC), SPLASH)?;
    for _ in 2..turn {
        b.turn(SPLASH, SPLASH)?;
    }
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), stage);
    Ok(())
}

#[test]
fn turn_five_still_blocks_growl() -> Result<()> {
    duration(5, 0)
}

gen3_regression! {
    "Guard Spec. remains personal. See docs/regressions.md.",
    #[test]
    fn only_gen3_loses_the_guard_on_turn_six() -> Result<()> {
        duration(6, if crate::GEN == 2 { 0 } else { -1 })
    }
}
