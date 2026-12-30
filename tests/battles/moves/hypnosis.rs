use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HYPNOSIS, types::PSYCHIC_TYPE, 20, None, Some(60))
}
