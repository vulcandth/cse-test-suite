use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(THUNDER_WAVE, types::ELECTRIC, 20, None, Some(100))
}
