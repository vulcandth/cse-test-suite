use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DOOM_DESIRE, types::STEEL, 5, Some(120), Some(85))
}
