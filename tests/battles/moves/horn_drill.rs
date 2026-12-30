use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HORN_DRILL, types::NORMAL, 5, None, Some(30))
}
