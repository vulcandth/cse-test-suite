use crate::support::{items::critical_item, prelude::*, sides::both_sides};

both_sides!(
    critical_hit_on_roll_63,
    critical_item(CHANSEY, item::LUCKY_PUNCH, TACKLE, 63, true)
);
both_sides!(
    ordinary_hit_on_roll_64,
    critical_item(CHANSEY, item::LUCKY_PUNCH, TACKLE, 64, false)
);
both_sides!(
    ordinary_hit_without_the_item,
    critical_item(CHANSEY, item::NO_ITEM, TACKLE, 63, false)
);
both_sides!(
    no_bonus_for_eevee,
    critical_item(EEVEE, item::LUCKY_PUNCH, TACKLE, 63, false)
);
both_sides!(
    slash_stacks_only_in_gen3,
    critical_item(CHANSEY, item::LUCKY_PUNCH, SLASH, 64, crate::GEN == 3),
    ignore_gen3 = "Lucky Punch fixes the critical rank at two. See docs/regressions.md."
);
both_sides!(
    slash_is_critical_just_below_rank_two,
    critical_item(CHANSEY, item::LUCKY_PUNCH, SLASH, 63, true)
);
