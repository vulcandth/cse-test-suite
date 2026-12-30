use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SWAGGER, types::NORMAL, 15, None, Some(90))
}
