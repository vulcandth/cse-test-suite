use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SNORE, types::NORMAL, 15, Some(40), Some(100))
}
