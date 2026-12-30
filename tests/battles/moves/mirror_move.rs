use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MIRROR_MOVE, types::FLYING, 20, None, None)
}
