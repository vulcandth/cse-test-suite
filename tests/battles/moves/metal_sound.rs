use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(METAL_SOUND, types::STEEL, 40, None, Some(85))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_special_defense_two_stages,
    change(METAL_SOUND, SpDefense, -2, 0, -2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(METAL_SOUND, SpDefense, -2, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(METAL_SOUND, SpDefense, -2, -6, -6)
);
