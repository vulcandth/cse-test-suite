//! Battle routine harness for CrystalShireEngine.
mod rom;
pub use anyhow::Result;
pub use rom::Rom;
mod battle;
pub use battle::{Battle, SIDES, Side};
