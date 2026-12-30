use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(POISONPOWDER, types::POISON, 35, None, Some(75))
}
