use crate::support::{
    attacks::{Physical, Special},
    items::item_power,
    prelude::*,
    sides::both_sides,
};

both_sides!(
    boosts_dragon_by_ten_percent,
    item_power(
        item::DRAGON_FANG,
        DRAGONBREATH,
        types::DRAGON,
        Special(60),
        true
    ),
    ignore_gen3 = "The item bonus is applied after division. See docs/regressions.md."
);
both_sides!(
    normal_damage_without_the_item,
    item_power(
        item::NO_ITEM,
        DRAGONBREATH,
        types::DRAGON,
        Special(60),
        false
    )
);
both_sides!(
    no_boost_for_tackle,
    item_power(
        item::DRAGON_FANG,
        TACKLE,
        types::NORMAL,
        Physical(35),
        false
    )
);
both_sides!(
    dragon_scale_does_not_boost_dragonbreath,
    item_power(
        item::DRAGON_SCALE,
        DRAGONBREATH,
        types::DRAGON,
        Special(60),
        false
    )
);
