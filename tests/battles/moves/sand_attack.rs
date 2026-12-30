use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SAND_ATTACK, types::GROUND, 15, None, Some(100))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_accuracy_one_stage,
    change(SAND_ATTACK, Accuracy, -1, 0, -1)
);
both_sides!(
    stops_at_the_stage_limit,
    change(SAND_ATTACK, Accuracy, -1, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(SAND_ATTACK, Accuracy, -1, -6, -6)
);
