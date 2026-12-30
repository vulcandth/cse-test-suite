use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TAUNT, types::DARK, 20, None, Some(100))
}
