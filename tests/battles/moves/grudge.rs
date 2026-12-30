use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(GRUDGE, types::GHOST, 5, None, Some(100))
}
