use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SUPER_FANG, types::NORMAL, 10, None, Some(90))
}
