use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(RETURN, types::NORMAL, 20, None, Some(100))
}
