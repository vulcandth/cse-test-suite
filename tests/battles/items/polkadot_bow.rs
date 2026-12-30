use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
    prelude::*,
    sides::both_sides,
};

both_sides!(
    boosts_normal_by_ten_percent,
    item_power(
        item::POLKADOT_BOW,
        STRENGTH,
        types::NORMAL,
        Physical(80),
        true
    )
);
both_sides!(
    normal_damage_without_the_item,
    item_power(item::NO_ITEM, STRENGTH, types::NORMAL, Physical(80), false)
);
both_sides!(
    no_boost_for_water_gun,
    item_power(
        item::POLKADOT_BOW,
        WATER_GUN,
        types::WATER,
        Special(40),
        false
    )
);
