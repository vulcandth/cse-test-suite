use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FLAIL, types::NORMAL, 15, None, Some(100))
}
