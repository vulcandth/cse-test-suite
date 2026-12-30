use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(REFLECT, types::PSYCHIC_TYPE, 20, None, None)
}
