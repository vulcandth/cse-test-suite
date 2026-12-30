use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(AGILITY, types::PSYCHIC_TYPE, 30, None, None)
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(raises_speed_two_stages, change(AGILITY, Speed, 2, 0, 2));
both_sides!(stops_at_the_stage_limit, change(AGILITY, Speed, 2, 5, 6));
both_sides!(cannot_pass_the_stage_limit, change(AGILITY, Speed, 2, 6, 6));
