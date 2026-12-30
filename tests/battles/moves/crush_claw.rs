use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::{attributes, defense_drop};
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(CRUSH_CLAW, types::NORMAL, 10, Some(75), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CRUSH_CLAW, types::NORMAL, Physical(75), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CRUSH_CLAW, types::NORMAL, Physical(75), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CRUSH_CLAW, types::NORMAL)
}

both_sides!(
    a_break_does_not_lower_defense,
    defense_drop(CRUSH_CLAW, 75, SUBSTITUTE, 0)
);

both_sides!(
    an_intact_substitute_protects_defense,
    defense_drop(CRUSH_CLAW, 20, SUBSTITUTE, 0)
);

both_sides!(
    a_direct_hit_can_lower_defense,
    defense_drop(CRUSH_CLAW, 75, SPLASH, 0)
);

both_sides!(
    a_direct_hit_can_leave_defense_alone,
    defense_drop(CRUSH_CLAW, 75, SPLASH, 255)
);

both_sides!(
    a_break_with_an_unsuccessful_roll,
    defense_drop(CRUSH_CLAW, 75, SUBSTITUTE, 255)
);
