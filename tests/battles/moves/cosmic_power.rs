use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(COSMIC_POWER, types::PSYCHIC_TYPE, 20, None, None)
}
