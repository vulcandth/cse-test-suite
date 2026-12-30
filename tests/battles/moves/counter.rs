use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        COUNTER,
        types::FIGHTING,
        20,
        None,
        if crate::GEN == 3 { Some(100) } else { None },
    )
}
