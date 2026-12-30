use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(POISON_GAS, types::POISON, 40, None, Some(55))
}
