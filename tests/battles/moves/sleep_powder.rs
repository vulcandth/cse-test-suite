use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SLEEP_POWDER, types::GRASS, 15, None, Some(75))
}
