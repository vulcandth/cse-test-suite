use crate::support::{attacks::Physical, items::item_power, prelude::*, sides::both_sides};

both_sides!(
    boosts_ghost_by_ten_percent,
    item_power(
        item::SPELL_TAG,
        SHADOW_BALL,
        types::GHOST,
        Physical(80),
        true
    )
);
both_sides!(
    normal_damage_without_the_item,
    item_power(
        item::NO_ITEM,
        SHADOW_BALL,
        types::GHOST,
        Physical(80),
        false
    )
);
both_sides!(
    no_boost_for_tackle,
    item_power(item::SPELL_TAG, TACKLE, types::NORMAL, Physical(35), false)
);
