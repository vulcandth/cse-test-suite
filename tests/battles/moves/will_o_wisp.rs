use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(WILL_O_WISP, types::FIRE, 15, None, Some(75))
}
