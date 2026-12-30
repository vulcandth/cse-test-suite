use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

mod bide;
mod charge;
mod conflict;
mod disable;
mod encore;
mod menu;
mod points;
mod rage;
mod rampage;
mod recharge;
mod rollout;
mod slots;
mod struggle;

// Include a healthy reserve so a rejected switch really tests the lock.
fn check_lock(b: &Battle, side: Side) -> Result<()> {
    assert!(b.state().active(side).locked_in());
    assert_eq!(b.fight_menu(side)?.actions, [Continue]);
    assert!(b.check_action(side, SPLASH).is_err());
    assert!(b.check_action(side, switch(2)).is_err());
    b.check_action(side, Continue)
}
fn free(b: &Battle, side: Side) -> Result<()> {
    assert!(!b.state().active(side).locked_in());
    assert!(b.check_action(side, Continue).is_err());
    b.check_action(side, SPLASH)?;
    b.check_action(side, switch(2))
}
fn reserve() -> Mon {
    mon(MAGIKARP, [SPLASH])
}

const DISABLE_TIME: &str = "BattleCommand_Disable.loop2";
const ENCORE_TIME: &str = "BattleCommand_Encore.got_move";
