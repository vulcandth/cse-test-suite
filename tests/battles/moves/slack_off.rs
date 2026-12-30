use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SLACK_OFF, types::NORMAL, 10, None, None)
}
