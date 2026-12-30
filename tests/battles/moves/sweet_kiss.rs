use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SWEET_KISS, types::NORMAL, 10, None, Some(75))
}
