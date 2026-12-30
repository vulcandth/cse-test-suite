use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PSYWAVE, types::PSYCHIC_TYPE, 15, None, Some(80))
}
