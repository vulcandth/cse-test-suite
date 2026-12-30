use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(STRING_SHOT, types::BUG, 40, None, Some(95))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_speed_one_stage,
    change(STRING_SHOT, Speed, -1, 0, -1)
);
both_sides!(
    stops_at_the_stage_limit,
    change(STRING_SHOT, Speed, -1, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(STRING_SHOT, Speed, -1, -6, -6)
);
