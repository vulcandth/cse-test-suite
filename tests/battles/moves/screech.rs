use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SCREECH, types::NORMAL, 40, None, Some(85))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_defense_two_stages,
    change(SCREECH, Defense, -2, 0, -2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(SCREECH, Defense, -2, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(SCREECH, Defense, -2, -6, -6)
);
