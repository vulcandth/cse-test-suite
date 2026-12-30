use crate::support::{items::at_hp, prelude::*, sides::both_sides};

both_sides!(restores_30_hp, at_hp(item::GOLD_BERRY, 20, 30));
both_sides!(just_below_half_hp, at_hp(item::GOLD_BERRY, 64, 30));
both_sides!(
    at_half_hp,
    at_hp(item::GOLD_BERRY, 65, if crate::GEN == 3 { 30 } else { 0 })
);
both_sides!(just_above_half_hp, at_hp(item::GOLD_BERRY, 66, 0));
both_sides!(
    healthy_holder_keeps_the_item,
    at_hp(item::GOLD_BERRY, 130, 0)
);
both_sides!(no_recovery_without_the_item, at_hp(item::NO_ITEM, 20, 0));
