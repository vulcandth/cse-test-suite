use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TRIPLE_KICK, types::FIGHTING, 10, Some(10), Some(90))
}
