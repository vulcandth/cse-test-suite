use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PERISH_SONG, types::NORMAL, 5, None, None)
}
