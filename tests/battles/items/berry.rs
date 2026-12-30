use crate::support::{items::at_hp, prelude::*, sides::both_sides};

both_sides!(restores_10_hp, at_hp(item::BERRY, 20, 10));
both_sides!(just_below_half_hp, at_hp(item::BERRY, 64, 10));
both_sides!(
    at_half_hp,
    at_hp(item::BERRY, 65, if crate::GEN == 3 { 10 } else { 0 })
);
both_sides!(just_above_half_hp, at_hp(item::BERRY, 66, 0));
both_sides!(healthy_holder_keeps_the_item, at_hp(item::BERRY, 130, 0));
both_sides!(no_recovery_without_the_item, at_hp(item::NO_ITEM, 20, 0));
