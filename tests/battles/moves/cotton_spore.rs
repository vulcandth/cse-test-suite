use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(COTTON_SPORE, types::GRASS, 40, None, Some(85))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_speed_two_stages,
    change(COTTON_SPORE, Speed, -2, 0, -2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(COTTON_SPORE, Speed, -2, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(COTTON_SPORE, Speed, -2, -6, -6)
);
