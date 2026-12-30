use crate::support::{attacks::Physical, items::item_power, prelude::*, sides::both_sides};

both_sides!(
    boosts_ground_by_ten_percent,
    item_power(
        item::SOFT_SAND,
        EARTHQUAKE,
        types::GROUND,
        Physical(100),
        true
    )
);
both_sides!(
    normal_damage_without_the_item,
    item_power(
        item::NO_ITEM,
        EARTHQUAKE,
        types::GROUND,
        Physical(100),
        false
    )
);
both_sides!(
    no_boost_for_tackle,
    item_power(item::SOFT_SAND, TACKLE, types::NORMAL, Physical(35), false)
);
