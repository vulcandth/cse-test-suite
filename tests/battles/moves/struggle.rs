use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(STRUGGLE, types::NORMAL, 1, Some(50), Some(100))
}
