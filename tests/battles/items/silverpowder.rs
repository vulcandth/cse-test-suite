use crate::support::{attacks::Physical, items::item_power, prelude::*, sides::both_sides};

both_sides!(
    boosts_bug_by_ten_percent,
    item_power(
        item::SILVERPOWDER,
        MEGAHORN,
        types::BUG,
        Physical(120),
        true
    ),
    ignore_gen3 = "The item bonus is applied after division. See docs/regressions.md."
);
both_sides!(
    normal_damage_without_the_item,
    item_power(item::NO_ITEM, MEGAHORN, types::BUG, Physical(120), false)
);
both_sides!(
    no_boost_for_tackle,
    item_power(
        item::SILVERPOWDER,
        TACKLE,
        types::NORMAL,
        Physical(35),
        false
    )
);
