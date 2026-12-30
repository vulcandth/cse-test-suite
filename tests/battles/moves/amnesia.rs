use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(AMNESIA, types::PSYCHIC_TYPE, 20, None, None)
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    raises_special_defense_two_stages,
    change(AMNESIA, SpDefense, 2, 0, 2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(AMNESIA, SpDefense, 2, 5, 6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(AMNESIA, SpDefense, 2, 6, 6)
);
