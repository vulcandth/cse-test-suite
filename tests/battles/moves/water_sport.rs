use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(WATER_SPORT, types::WATER, 15, None, None)
}
