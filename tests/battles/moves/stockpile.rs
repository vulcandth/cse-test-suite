use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
#[ignore = "Gen3 Stockpile has 20 PP instead of 10"]
fn move_data() -> Result<()> {
    attributes(STOCKPILE, types::NORMAL, 10, None, None)
}
