use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TRICK, types::PSYCHIC_TYPE, 10, None, Some(100))
}
