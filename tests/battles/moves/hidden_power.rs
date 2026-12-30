use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HIDDEN_POWER, types::NORMAL, 15, None, Some(100))
}
