use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FUTURE_SIGHT, types::PSYCHIC_TYPE, 15, Some(80), Some(90))
}
