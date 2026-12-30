use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SANDSTORM, types::ROCK, 10, None, None)
}
