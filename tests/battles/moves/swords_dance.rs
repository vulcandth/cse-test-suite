use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SWORDS_DANCE, types::NORMAL, 30, None, None)
}

use crate::support::{moves::change, sides::both_sides};
both_sides!(
    raises_attack_two_stages,
    change(SWORDS_DANCE, Attack, 2, 0, 2)
);
both_sides!(
    stops_at_the_stage_limit,
    change(SWORDS_DANCE, Attack, 2, 5, 6)
);
both_sides!(
    cannot_pass_the_stage_limit,
    change(SWORDS_DANCE, Attack, 2, 6, 6)
);
