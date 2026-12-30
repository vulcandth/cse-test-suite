use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SEISMIC_TOSS, types::FIGHTING, 20, None, Some(100))
}
