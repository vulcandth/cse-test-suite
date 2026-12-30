use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SPIT_UP, types::NORMAL, 10, None, Some(100))
}
