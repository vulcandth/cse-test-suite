use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(AROMATHERAPY, types::GRASS, 5, None, None)
}
