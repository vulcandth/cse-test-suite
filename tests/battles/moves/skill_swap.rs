use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SKILL_SWAP, types::PSYCHIC_TYPE, 10, None, None)
}
