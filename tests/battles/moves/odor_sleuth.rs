use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ODOR_SLEUTH, types::NORMAL, 40, None, Some(100))
}
