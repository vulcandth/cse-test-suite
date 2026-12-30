use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MAGNITUDE, types::GROUND, 30, None, Some(100))
}
