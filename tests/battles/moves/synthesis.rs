use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SYNTHESIS, types::GRASS, 5, None, None)
}
