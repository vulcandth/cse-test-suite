use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(LEECH_SEED, types::GRASS, 10, None, Some(90))
}
