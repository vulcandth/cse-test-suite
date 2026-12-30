use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FEATHERDANCE, types::FLYING, 15, None, Some(100))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_attack_two_stages,
    change(FEATHERDANCE, Attack, -2, 0, -2),
    ignore_both = "Gen3 does not apply the two-stage effect"
);
both_sides!(
    stops_at_the_stage_limit,
    change(FEATHERDANCE, Attack, -2, -5, -6),
    ignore_both = "Gen3 does not apply the two-stage effect"
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(FEATHERDANCE, Attack, -2, -6, -6)
);
