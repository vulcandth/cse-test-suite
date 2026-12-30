use super::*;

fn attempt(side: Side, movement: Move, own: Item, target: Item, wild: bool) -> Result<()> {
    let setup = builder(
        side,
        mon(MEW, [movement]).item(own),
        mon(EEVEE, [SPLASH]).item(target),
    )
    .bag([(METAL_COAT, 2), (BERRY, 3)]);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    let t = attack(&mut b, side, movement)?;
    let take = can_take(side) && own == NO_ITEM && target != FLOWER_MAIL;
    assert_eq!(t.after.active(side).item, if take { target } else { own });
    assert_eq!(
        t.after.active(side.other()).item,
        if take { NO_ITEM } else { target }
    );
    assert_eq!(b.party(Player, 1)?.item, t.after.player.item);
    assert_eq!(b.quantity(METAL_COAT)?, 2);
    assert_eq!(b.quantity(BERRY)?, 3);
    Ok(())
}

both_sides!(
    thief_empty_wild_slot,
    attempt(THIEF, NO_ITEM, METAL_COAT, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_empty_trainer_slot,
    attempt(THIEF, NO_ITEM, METAL_COAT, false),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_occupied_wild_slot,
    attempt(THIEF, EVERSTONE, METAL_COAT, true)
);
both_sides!(
    thief_occupied_trainer_slot,
    attempt(THIEF, EVERSTONE, METAL_COAT, false)
);
both_sides!(
    thief_no_extra_berry_in_bag,
    attempt(THIEF, EVERSTONE, BERRY, true)
);
both_sides!(
    thief_wild_berry,
    attempt(THIEF, NO_ITEM, BERRY, true),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(thief_wild_mail, attempt(THIEF, NO_ITEM, FLOWER_MAIL, true));

gen3_only! {
    both_sides!(
        covet_empty_wild_slot,
        attempt(COVET, NO_ITEM, METAL_COAT, true),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_empty_trainer_slot,
        attempt(COVET, NO_ITEM, METAL_COAT, false),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_occupied_wild_slot,
        attempt(COVET, EVERSTONE, METAL_COAT, true)
    );
    both_sides!(
        covet_occupied_trainer_slot,
        attempt(COVET, EVERSTONE, METAL_COAT, false)
    );
    both_sides!(
        covet_no_extra_berry_in_bag,
        attempt(COVET, EVERSTONE, BERRY, true)
    );
    both_sides!(
        covet_wild_berry,
        attempt(COVET, NO_ITEM, BERRY, true),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(covet_wild_mail, attempt(COVET, NO_ITEM, FLOWER_MAIL, true));
}
