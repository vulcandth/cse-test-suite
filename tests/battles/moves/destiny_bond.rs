use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DESTINY_BOND, types::GHOST, 5, None, None)
}
