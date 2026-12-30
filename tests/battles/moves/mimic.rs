use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        MIMIC,
        types::NORMAL,
        10,
        None,
        if crate::GEN == 2 { Some(100) } else { None },
    )
}
