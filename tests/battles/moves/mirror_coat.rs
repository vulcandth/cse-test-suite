use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        MIRROR_COAT,
        types::PSYCHIC_TYPE,
        20,
        None,
        if crate::GEN == 3 { Some(100) } else { None },
    )
}
