use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(RAIN_DANCE, types::WATER, 5, None, None)
}
