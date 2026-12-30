use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SWEET_SCENT, types::NORMAL, 20, None, Some(100))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_evasion_one_stage,
    change(SWEET_SCENT, Evasion, -1, 0, -1)
);
both_sides!(
    stops_at_the_stage_limit,
    change(SWEET_SCENT, Evasion, -1, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(SWEET_SCENT, Evasion, -1, -6, -6)
);
