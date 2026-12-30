use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DREAM_EATER, types::PSYCHIC_TYPE, 15, Some(100), Some(100))
}
