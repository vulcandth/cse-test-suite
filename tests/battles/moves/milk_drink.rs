use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MILK_DRINK, types::NORMAL, 10, None, None)
}
