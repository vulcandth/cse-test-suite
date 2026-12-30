use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CAMOUFLAGE, types::NORMAL, 20, None, None)
}
