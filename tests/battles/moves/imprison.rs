use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(IMPRISON, types::PSYCHIC_TYPE, 10, None, None)
}
