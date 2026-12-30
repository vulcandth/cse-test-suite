use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FAKE_TEARS, types::DARK, 20, None, Some(100))
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    lowers_special_defense_two_stages,
    change(FAKE_TEARS, SpDefense, -2, 0, -2),
    ignore_both = "Gen3 does not apply the two-stage effect"
);
both_sides!(
    stops_at_the_stage_limit,
    change(FAKE_TEARS, SpDefense, -2, -5, -6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(FAKE_TEARS, SpDefense, -2, -6, -6)
);
