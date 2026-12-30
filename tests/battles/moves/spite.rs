use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SPITE, types::GHOST, 10, None, Some(100))
}
