use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(GRASSWHISTLE, types::GRASS, 15, None, Some(55))
}
