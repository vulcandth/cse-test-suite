use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BATON_PASS, types::NORMAL, 40, None, None)
}
