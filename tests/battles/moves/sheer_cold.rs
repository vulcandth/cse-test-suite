use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SHEER_COLD, types::ICE, 5, None, Some(30))
}
