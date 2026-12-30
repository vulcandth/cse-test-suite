use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(STUN_SPORE, types::GRASS, 30, None, Some(75))
}
