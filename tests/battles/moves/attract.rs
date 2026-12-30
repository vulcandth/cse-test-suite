use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ATTRACT, types::NORMAL, 15, None, Some(100))
}
