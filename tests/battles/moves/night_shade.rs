use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(NIGHT_SHADE, types::GHOST, 15, None, Some(100))
}
