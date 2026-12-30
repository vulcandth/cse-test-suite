use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BLOCK, types::NORMAL, 5, None, None)
}
