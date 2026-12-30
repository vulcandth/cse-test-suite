use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
    prelude::*,
    sides::both_sides,
};

both_sides!(
    boosts_water_by_ten_percent,
    item_power(item::MYSTIC_WATER, SURF, types::WATER, Special(95), true)
);
both_sides!(
    normal_damage_without_the_item,
    item_power(item::NO_ITEM, SURF, types::WATER, Special(95), false)
);
both_sides!(
    no_boost_for_tackle,
    item_power(
        item::MYSTIC_WATER,
        TACKLE,
        types::NORMAL,
        Physical(35),
        false
    )
);
