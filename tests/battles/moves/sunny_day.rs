use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SUNNY_DAY, types::FIRE, 5, None, None)
}
