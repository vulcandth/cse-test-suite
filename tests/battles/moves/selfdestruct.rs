use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SELFDESTRUCT, types::NORMAL, 5, Some(200), Some(100))
}
