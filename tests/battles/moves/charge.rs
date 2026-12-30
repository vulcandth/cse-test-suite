use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CHARGE, types::ELECTRIC, 20, None, None)
}
