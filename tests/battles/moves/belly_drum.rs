use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BELLY_DRUM, types::NORMAL, 10, None, None)
}
