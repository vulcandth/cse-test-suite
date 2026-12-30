use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TOXIC, types::POISON, 10, None, Some(85))
}
