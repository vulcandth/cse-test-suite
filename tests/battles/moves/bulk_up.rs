use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BULK_UP, types::FIGHTING, 20, None, None)
}
