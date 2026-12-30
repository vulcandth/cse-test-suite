use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn attempt(b: &mut Battle, side: Side, movement: Move, roll: u8, count: u8) -> Result<Turn> {
    // Against Splash the only random decision is the shared Protect check.
    let t = play(b.optional_rolls([roll]), side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(
        t.before.active(side).pp(movement),
        t.after.active(side).pp(movement) + 1
    );
    assert_eq!(t.after.active(side).protection_count, count);
    let active = t.after_first.active(side);
    assert_eq!(active.protected(), count > 0 && movement != ENDURE);
    assert_eq!(active.enduring(), count > 0 && movement == ENDURE);
    let message = if movement == ENDURE {
        "BracedItselfText"
    } else {
        "ProtectedItselfText"
    };
    assert_eq!(t.messages.contains(message), count > 0);
    Ok(t)
}
mod chain;
mod direct;
mod field;
mod residual;
mod roar;
mod survival;
