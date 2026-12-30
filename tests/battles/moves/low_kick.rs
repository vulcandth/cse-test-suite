use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        LOW_KICK,
        types::FIGHTING,
        20,
        if crate::GEN == 2 { Some(50) } else { None },
        Some(if crate::GEN == 2 { 90 } else { 100 }),
    )
}
