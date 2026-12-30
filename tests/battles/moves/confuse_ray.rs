use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CONFUSE_RAY, types::GHOST, 10, None, Some(100))
}
