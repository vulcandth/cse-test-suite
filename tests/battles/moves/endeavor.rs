use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ENDEAVOR, types::NORMAL, 5, None, Some(100))
}
