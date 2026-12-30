use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(INGRAIN, types::GRASS, 20, None, None)
}
