use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TORMENT, types::DARK, 15, None, Some(100))
}
