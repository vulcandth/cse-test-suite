use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(EXPLOSION, types::NORMAL, 5, Some(250), Some(100))
}
