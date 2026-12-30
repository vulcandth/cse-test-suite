use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BEAT_UP, types::DARK, 10, Some(10), Some(100))
}
