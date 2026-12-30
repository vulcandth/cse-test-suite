use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(TAIL_GLOW, types::BUG, 20, None, None)
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    raises_special_attack_two_stages,
    change(TAIL_GLOW, SpAttack, 2, 0, 2),
    ignore_both = "Gen3 does not apply the two-stage effect"
);
both_sides!(
    stops_at_the_stage_limit,
    change(TAIL_GLOW, SpAttack, 2, 5, 6),
    ignore_both = "Gen3 does not apply the two-stage effect"
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(TAIL_GLOW, SpAttack, 2, 6, 6)
);
