//! Battle outcomes and party effects on the way back to the map.
//! See docs/sources.md for the Crystal and Generation III differences.
use crate::support::prelude::*;

fn lead() -> Mon {
    mon(MEW, [DRAGON_RAGE, SPLASH])
}

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}
fn win(team: impl Into<Team>, visited: bool, wild: bool) -> Result<Battle> {
    let mut builder = Battle::builder(team, target());
    if visited {
        builder = builder.visited_goldenrod();
    }
    if wild {
        builder = builder.wild();
    }
    let mut b = builder.start()?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    Ok(b)
}
mod eggs;
mod goldenrod;
mod outcomes;
mod party;
mod pokerus;
