use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        NIGHTMARE,
        types::GHOST,
        15,
        None,
        if crate::GEN == 3 { Some(100) } else { None },
    )
}
