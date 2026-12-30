use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
    prelude::*,
    sides::both_sides,
};

both_sides!(
    boosts_grass_by_ten_percent,
    item_power(
        item::MIRACLE_SEED,
        RAZOR_LEAF,
        types::GRASS,
        Special(55),
        true
    ),
    ignore_gen3 = "The item bonus is applied after division. See docs/regressions.md."
);
both_sides!(
    normal_damage_without_the_item,
    item_power(item::NO_ITEM, RAZOR_LEAF, types::GRASS, Special(55), false)
);
both_sides!(
    no_boost_for_tackle,
    item_power(
        item::MIRACLE_SEED,
        TACKLE,
        types::NORMAL,
        Physical(35),
        false
    )
);
