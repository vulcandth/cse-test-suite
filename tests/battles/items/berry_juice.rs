use crate::support::{items::at_hp, prelude::*, sides::both_sides};

both_sides!(restores_20_hp, at_hp(item::BERRY_JUICE, 20, 20));
both_sides!(just_below_half_hp, at_hp(item::BERRY_JUICE, 64, 20));
both_sides!(
    at_half_hp,
    at_hp(item::BERRY_JUICE, 65, if crate::GEN == 3 { 20 } else { 0 })
);
both_sides!(just_above_half_hp, at_hp(item::BERRY_JUICE, 66, 0));
both_sides!(
    healthy_holder_keeps_the_item,
    at_hp(item::BERRY_JUICE, 130, 0)
);
both_sides!(no_recovery_without_the_item, at_hp(item::NO_ITEM, 20, 0));
