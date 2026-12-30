use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FISSURE, types::GROUND, 5, None, Some(30))
}
