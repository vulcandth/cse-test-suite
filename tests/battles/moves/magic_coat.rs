use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MAGIC_COAT, types::PSYCHIC_TYPE, 15, None, Some(100))
}
