use super::*;

both_sides!(
    an_empty_slot_permits_theft,
    steal(COVET, NO_ITEM, METAL_COAT, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    an_occupied_slot_prevents_theft,
    steal(COVET, EVERSTONE, METAL_COAT, false)
);
both_sides!(
    an_empty_target_gives_no_item,
    steal(COVET, NO_ITEM, NO_ITEM, false)
);
both_sides!(
    an_empty_target_cannot_take_the_users_item,
    steal(COVET, EVERSTONE, NO_ITEM, false)
);
both_sides!(
    identical_items_stay_put,
    steal(COVET, METAL_COAT, METAL_COAT, false)
);
both_sides!(
    a_pink_bow_is_removable,
    steal(COVET, NO_ITEM, PINK_BOW, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    flower_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::FLOWER_MAIL, false)
);
both_sides!(
    surf_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::SURF_MAIL, false)
);
both_sides!(
    litebluemail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::LITEBLUEMAIL, false)
);
both_sides!(
    portraitmail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::PORTRAITMAIL, false)
);
both_sides!(
    lovely_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::LOVELY_MAIL, false)
);
both_sides!(
    eon_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::EON_MAIL, false)
);
both_sides!(
    morph_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::MORPH_MAIL, false)
);
both_sides!(
    bluesky_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::BLUESKY_MAIL, false)
);
both_sides!(
    music_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::MUSIC_MAIL, false)
);
both_sides!(
    mirage_mail_stays_on_the_target,
    steal(COVET, NO_ITEM, item::MIRAGE_MAIL, false)
);
both_sides!(
    metal_coat_on_a_knockout,
    knockout(COVET, 1),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    metal_coat_on_a_survivor,
    knockout(COVET, 120),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_heals_the_new_holder,
    recovery(COVET, BERRY, 10, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    leftovers_heal_the_new_holder,
    recovery(COVET, LEFTOVERS, 10, false),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_metal_coat_does_not_heal,
    recovery(COVET, METAL_COAT, 0, false),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    an_empty_slot_intercepts_the_berry,
    intercept(COVET, NO_ITEM),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    an_occupied_slot_lets_the_target_eat,
    intercept(COVET, EVERSTONE)
);

fn immunity(side: Side, species: Species) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [COVET]),
        mon(species, [SPLASH]).item(METAL_COAT),
    )?;
    let t = play(&mut b, side, COVET, SPLASH)?;
    let hit = species != GASTLY;
    assert_eq!(t.hits.len(), usize::from(hit));
    let take = hit && can_take(side);
    held(&b, side, if take { METAL_COAT } else { NO_ITEM })?;
    held(&b, side.other(), if take { NO_ITEM } else { METAL_COAT })
}

both_sides!(ghost_immunity_prevents_theft, immunity(GASTLY));
both_sides!(
    normal_types_can_be_hit,
    immunity(EEVEE),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);

both_sides!(
    a_berry_at_half_moving_first,
    receive(COVET, 87, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_at_half_moving_last,
    receive(COVET, 87, false),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_above_half_moving_first,
    receive(COVET, 88, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_above_half_moving_last,
    receive(COVET, 88, false),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_before_seismic_toss_at_50,
    survive(COVET, BERRY, 50),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_berry_before_seismic_toss_at_51,
    survive(COVET, BERRY, 51),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_metal_coat_before_seismic_toss_at_50,
    survive(COVET, METAL_COAT, 50),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    a_metal_coat_before_seismic_toss_at_51,
    survive(COVET, METAL_COAT, 51),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    brightpowder_on_a_hit,
    powder(COVET, 0),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(brightpowder_on_a_miss, powder(COVET, 255));
