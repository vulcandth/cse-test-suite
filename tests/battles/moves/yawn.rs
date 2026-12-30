use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(YAWN, types::NORMAL, 10, None, None)
}
