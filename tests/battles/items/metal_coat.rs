use crate::support::{attacks::Physical, items::item_power, prelude::*, sides::both_sides};

both_sides!(
    boosts_steel_by_ten_percent,
    item_power(
        item::METAL_COAT,
        IRON_TAIL,
        types::STEEL,
        Physical(100),
        true
    )
);
both_sides!(
    normal_damage_without_the_item,
    item_power(item::NO_ITEM, IRON_TAIL, types::STEEL, Physical(100), false)
);
both_sides!(
    no_boost_for_tackle,
    item_power(item::METAL_COAT, TACKLE, types::NORMAL, Physical(35), false)
);
