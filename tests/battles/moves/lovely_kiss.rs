use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(LOVELY_KISS, types::NORMAL, 10, None, Some(75))
}
