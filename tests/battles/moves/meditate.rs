use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MEDITATE, types::PSYCHIC_TYPE, 40, None, None)
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(raises_attack_one_stage, change(MEDITATE, Attack, 1, 0, 1));
both_sides!(stops_at_the_stage_limit, change(MEDITATE, Attack, 1, 5, 6));
both_sides!(
    cannot_pass_the_stage_limit,
    change(MEDITATE, Attack, 1, 6, 6)
);
