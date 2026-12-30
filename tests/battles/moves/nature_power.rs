use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(NATURE_POWER, types::NORMAL, 20, None, None)
}
