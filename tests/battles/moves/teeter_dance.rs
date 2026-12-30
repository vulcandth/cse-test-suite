use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TEETER_DANCE, types::NORMAL, 20, None, Some(100))
}
