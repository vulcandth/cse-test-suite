use crate::support::{attacks::Physical, items::item_power, prelude::*, sides::both_sides};

core_only! { const BELT: Item = item::BLACKBELT_I; }
gen3_only! { const BELT: Item = item::BLACK_BELT_I; }

both_sides!(
    boosts_fighting_by_ten_percent,
    item_power(BELT, KARATE_CHOP, types::FIGHTING, Physical(50), true)
);
both_sides!(
    normal_damage_without_the_item,
    item_power(
        item::NO_ITEM,
        KARATE_CHOP,
        types::FIGHTING,
        Physical(50),
        false
    )
);
both_sides!(
    no_boost_for_tackle,
    item_power(BELT, TACKLE, types::NORMAL, Physical(35), false)
);
