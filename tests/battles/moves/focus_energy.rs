use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FOCUS_ENERGY, types::NORMAL, 30, None, None)
}
