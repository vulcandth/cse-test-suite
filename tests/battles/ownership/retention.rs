use super::*;

fn recall(side: Side, movement: Move, start: Item, bench: Side) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [movement, SPLASH]).item(start),
            mon(ONIX, [SPLASH]).item(PINK_BOW),
        ],
        [
            mon(EEVEE, [SPLASH]).item(METAL_COAT),
            mon(ONIX, [SPLASH]).item(PINK_BOW),
        ],
    )?;
    attack(&mut b, side, movement)?;
    let take = can_take(side) && start == NO_ITEM;
    let receiver = if take { METAL_COAT } else { start };
    let donor = if take { NO_ITEM } else { METAL_COAT };
    play(&mut b, bench, switch(2), SPLASH)?;
    held(&b, bench, PINK_BOW)?;
    assert_eq!(b.party(side, 1)?.item, receiver);
    assert_eq!(b.party(side.other(), 1)?.item, donor);
    play(&mut b, bench, switch(1), SPLASH)?;
    held(&b, side, receiver)?;
    held(&b, side.other(), donor)
}

fn user(side: Side, movement: Move, start: Item) -> Result<()> {
    recall(side, movement, start, side)
}

fn target(side: Side, movement: Move, start: Item) -> Result<()> {
    recall(side, movement, start, side.other())
}

fn escape(movement: Move, own: Item, bench: bool) -> Result<()> {
    let mut b = Battle::wild(
        [
            mon(MEW, [movement, SPLASH]).item(own),
            mon(JOLTEON, [SPLASH]).item(PINK_BOW),
        ],
        mon(EEVEE, [SPLASH]).item(METAL_COAT),
    )?;
    attack(&mut b, Player, movement)?;
    if bench {
        b.turn(switch(2), SPLASH)?;
    }
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    assert_eq!(
        b.party(Player, 1)?.item,
        if own == NO_ITEM { METAL_COAT } else { own }
    );
    assert_eq!(b.party(Player, 2)?.item, PINK_BOW);
    Ok(())
}

both_sides!(
    thief_user_returns_after_an_open_slot_attempt,
    user(THIEF, NO_ITEM),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_user_returns_after_a_full_slot_attempt,
    user(THIEF, EVERSTONE)
);
both_sides!(
    thief_target_returns_after_an_open_slot_attempt,
    target(THIEF, NO_ITEM),
    ignore_gen3_opponent = "Gen3 opponents can take the player’s item. See docs/regressions.md."
);
both_sides!(
    thief_target_returns_after_a_full_slot_attempt,
    target(THIEF, EVERSTONE)
);

#[test]
fn thief_escape_with_active_empty_slot() -> Result<()> {
    escape(THIEF, NO_ITEM, false)
}

#[test]
fn thief_escape_with_active_full_slot() -> Result<()> {
    escape(THIEF, EVERSTONE, false)
}

#[test]
fn thief_escape_with_benched_empty_slot() -> Result<()> {
    escape(THIEF, NO_ITEM, true)
}

#[test]
fn thief_escape_with_benched_full_slot() -> Result<()> {
    escape(THIEF, EVERSTONE, true)
}

gen3_only! {
    both_sides!(
        covet_user_returns_after_an_open_slot_attempt,
        user(COVET, NO_ITEM),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_user_returns_after_a_full_slot_attempt,
        user(COVET, EVERSTONE)
    );
    both_sides!(
        covet_target_returns_after_an_open_slot_attempt,
        target(COVET, NO_ITEM),
        ignore_gen3_opponent =
            "Gen3 opponents can take the player’s item. See docs/regressions.md."
    );
    both_sides!(
        covet_target_returns_after_a_full_slot_attempt,
        target(COVET, EVERSTONE)
    );
    #[test]
    fn covet_escape_with_active_empty_slot() -> Result<()> {
        escape(COVET, NO_ITEM, false)
    }

    #[test]
    fn covet_escape_with_active_full_slot() -> Result<()> {
        escape(COVET, EVERSTONE, false)
    }

    #[test]
    fn covet_escape_with_benched_empty_slot() -> Result<()> {
        escape(COVET, NO_ITEM, true)
    }

    #[test]
    fn covet_escape_with_benched_full_slot() -> Result<()> {
        escape(COVET, EVERSTONE, true)
    }
}

fn loss(movement: Move, own: Item) -> Result<()> {
    let mut b = Battle::wild(
        mon(JOLTEON, [SPLASH]).item(METAL_COAT),
        mon(MEW, [movement]).item(own),
    )?;
    attack(&mut b, Opponent, movement)?;
    let t = b.turn(Run, movement)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    let lost = can_take(Opponent) && own == NO_ITEM;
    assert_eq!(
        b.party(Player, 1)?.item,
        if lost { NO_ITEM } else { METAL_COAT }
    );
    Ok(())
}

gen3_regression! {
    "Gen3 opponents can take the player’s item. See docs/regressions.md.",
    #[test]
    fn escape_after_facing_thief_with_an_open_slot() -> Result<()> {
        loss(THIEF, NO_ITEM)
    }
}

#[test]
fn escape_after_facing_thief_with_a_full_slot() -> Result<()> {
    loss(THIEF, EVERSTONE)
}

gen3_only! {
    #[test]
    #[ignore = "Gen3 opponents can take the player’s item. See docs/regressions.md."]
    fn escape_after_facing_covet_with_an_open_slot() -> Result<()> {
        loss(COVET, NO_ITEM)
    }

    #[test]
    fn escape_after_facing_covet_with_a_full_slot() -> Result<()> {
        loss(COVET, EVERSTONE)
    }
}
