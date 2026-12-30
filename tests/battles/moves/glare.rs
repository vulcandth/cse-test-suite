use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(GLARE, types::NORMAL, 30, None, Some(75))
}
