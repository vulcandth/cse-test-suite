use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FORESIGHT, types::NORMAL, 40, None, Some(100))
}
