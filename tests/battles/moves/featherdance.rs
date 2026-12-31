use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FEATHERDANCE, types::FLYING, 15, None, Some(100))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_attack_two_stages,
    change(FEATHERDANCE, Attack, -2, 0, -2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(FEATHERDANCE, Attack, -2, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(FEATHERDANCE, Attack, -2, -6, -6)
);
