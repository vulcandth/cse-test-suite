use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SLEEP_TALK, types::NORMAL, 10, None, None)
}
