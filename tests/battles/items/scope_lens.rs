use crate::support::{items::critical_item, prelude::*, sides::both_sides};

both_sides!(
    critical_hit_on_roll_31,
    critical_item(EEVEE, item::SCOPE_LENS, TACKLE, 31, true)
);
both_sides!(
    ordinary_hit_on_roll_32,
    critical_item(EEVEE, item::SCOPE_LENS, TACKLE, 32, false)
);
both_sides!(
    ordinary_hit_without_the_item,
    critical_item(EEVEE, item::NO_ITEM, TACKLE, 31, false)
);
both_sides!(
    slash_also_raises_the_critical_rank,
    critical_item(EEVEE, item::SCOPE_LENS, SLASH, 63, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    slash_and_lens_on_roll_64,
    critical_item(EEVEE, item::SCOPE_LENS, SLASH, 64, crate::GEN == 2),
    ignore_core = "High-critical moves lose their move index. See docs/regressions.md."
);

both_sides!(
    slash_on_roll_31,
    critical_item(EEVEE, item::SCOPE_LENS, SLASH, 31, true)
);
