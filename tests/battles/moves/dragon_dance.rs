use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DRAGON_DANCE, types::DRAGON, 20, None, None)
}
