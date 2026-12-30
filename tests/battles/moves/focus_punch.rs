use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FOCUS_PUNCH, types::FIGHTING, 20, Some(150), Some(100))
}
