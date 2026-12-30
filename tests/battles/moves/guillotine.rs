use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(GUILLOTINE, types::NORMAL, 5, None, Some(30))
}
