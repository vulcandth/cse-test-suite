use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DISABLE, types::NORMAL, 20, None, Some(55))
}
