//! Read all three places an item could finish after catching its owner.
//! Existing stacks make a duplicated or redirected item observable.
use super::*;
use item::MASTER_BALL;
fn capture(
    size: usize,
    actions: (Move, Move),
    items: (Item, Item),
    expected: (Item, Item),
) -> Result<()> {
    let (player, wild) = actions;
    let user = if player == SPLASH {
        mon(MEW, [SPLASH])
    } else {
        mon(MEW, [player, SPLASH])
    };
    let mut party = vec![mon(EEVEE, [SPLASH]); size];
    party[0] = user.item(items.0);
    let foe = if wild == SPLASH {
        mon(SNORLAX, [SPLASH])
    } else {
        mon(SNORLAX, [wild, SPLASH])
    };
    let mut b = Battle::builder(party, foe.item(items.1))
        .wild()
        .bag([
            (MASTER_BALL, 1),
            (METAL_COAT, 2),
            (BERRY, 3),
            (PINK_BOW, 4),
            (EVERSTONE, 5),
        ])
        .start()?;
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    let t = b.turn(player, wild)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    let t = b.turn(use_item(MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    b.finish()?;
    let caught = if size == 6 {
        b.boxed(1, 1)?.expect("boxed Snorlax").member
    } else {
        b.party(Player, 6)?
    };
    assert_eq!(caught.species, SNORLAX);
    assert_eq!(b.quantity(MASTER_BALL)?, 0);
    for (item, count) in [(METAL_COAT, 2), (BERRY, 3), (PINK_BOW, 4), (EVERSTONE, 5)] {
        assert_eq!(b.quantity(item)?, count, "{item:?}");
    }
    assert_eq!((b.party(Player, 1)?.item, caught.item), expected);
    Ok(())
}
#[test]
fn party_splash_leaves_the_metal_coat() -> Result<()> {
    capture(
        5,
        (SPLASH, SPLASH),
        (NO_ITEM, METAL_COAT),
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
fn party_tackle_leaves_the_metal_coat() -> Result<()> {
    capture(
        5,
        (TACKLE, SPLASH),
        (NO_ITEM, METAL_COAT),
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
fn party_tackle_leaves_both_with_metal_coat() -> Result<()> {
    capture(
        5,
        (TACKLE, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

#[test]
fn party_thief_takes_the_metal_coat() -> Result<()> {
    capture(
        5,
        (THIEF, SPLASH),
        (NO_ITEM, METAL_COAT),
        (METAL_COAT, NO_ITEM),
    )
}

#[test]
fn party_thief_leaves_the_extra_metal_coat() -> Result<()> {
    capture(
        5,
        (THIEF, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

#[test]
fn party_wild_tackle_leaves_the_metal_coat() -> Result<()> {
    capture(
        5,
        (SPLASH, TACKLE),
        (METAL_COAT, NO_ITEM),
        (METAL_COAT, NO_ITEM),
    )
}

gen3_regression! {
    "A wild Gen3 opponent steals from the player. See docs/regressions.md.",
    #[test]
    fn party_wild_thief_with_an_empty_slot_and_metal_coat() -> Result<()> {
        capture(
            5,
            (SPLASH, THIEF),
            (METAL_COAT, NO_ITEM),
            (
                if crate::GEN == 2 { NO_ITEM } else { METAL_COAT },
                if crate::GEN == 2 { METAL_COAT } else { NO_ITEM },
            ),
        )
    }
}

#[test]
fn party_wild_thief_with_both_items_and_metal_coat() -> Result<()> {
    capture(
        5,
        (SPLASH, THIEF),
        (METAL_COAT, PINK_BOW),
        (METAL_COAT, PINK_BOW),
    )
}

#[test]
fn party_splash_leaves_the_berry() -> Result<()> {
    capture(5, (SPLASH, SPLASH), (NO_ITEM, BERRY), (NO_ITEM, BERRY))
}

#[test]
fn party_tackle_leaves_the_berry() -> Result<()> {
    capture(5, (TACKLE, SPLASH), (NO_ITEM, BERRY), (NO_ITEM, BERRY))
}

#[test]
fn party_tackle_leaves_both_with_berry() -> Result<()> {
    capture(5, (TACKLE, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
}

#[test]
fn party_thief_takes_the_berry() -> Result<()> {
    capture(5, (THIEF, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
}

#[test]
fn party_thief_leaves_the_extra_berry() -> Result<()> {
    capture(5, (THIEF, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
}

#[test]
fn party_wild_tackle_leaves_the_berry() -> Result<()> {
    capture(5, (SPLASH, TACKLE), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
}

gen3_regression! {
    "A wild Gen3 opponent steals from the player. See docs/regressions.md.",
    #[test]
    fn party_wild_thief_with_an_empty_slot_and_berry() -> Result<()> {
        capture(
            5,
            (SPLASH, THIEF),
            (BERRY, NO_ITEM),
            (
                if crate::GEN == 2 { NO_ITEM } else { BERRY },
                if crate::GEN == 2 { BERRY } else { NO_ITEM },
            ),
        )
    }
}

#[test]
fn party_wild_thief_with_both_items_and_berry() -> Result<()> {
    capture(5, (SPLASH, THIEF), (BERRY, PINK_BOW), (BERRY, PINK_BOW))
}

#[test]
fn party_thief_when_both_slots_are_empty() -> Result<()> {
    capture(5, (THIEF, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
}

#[test]
fn party_splash_when_both_slots_are_empty() -> Result<()> {
    capture(5, (SPLASH, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
}

#[test]
fn party_splash_with_only_a_player_item() -> Result<()> {
    capture(
        5,
        (SPLASH, SPLASH),
        (PINK_BOW, NO_ITEM),
        (PINK_BOW, NO_ITEM),
    )
}

#[test]
fn party_splash_leaves_both_items() -> Result<()> {
    capture(
        5,
        (SPLASH, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

#[test]
fn box_splash_leaves_the_metal_coat() -> Result<()> {
    capture(
        6,
        (SPLASH, SPLASH),
        (NO_ITEM, METAL_COAT),
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
fn box_tackle_leaves_the_metal_coat() -> Result<()> {
    capture(
        6,
        (TACKLE, SPLASH),
        (NO_ITEM, METAL_COAT),
        (NO_ITEM, METAL_COAT),
    )
}

#[test]
fn box_tackle_leaves_both_with_metal_coat() -> Result<()> {
    capture(
        6,
        (TACKLE, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

#[test]
fn box_thief_takes_the_metal_coat() -> Result<()> {
    capture(
        6,
        (THIEF, SPLASH),
        (NO_ITEM, METAL_COAT),
        (METAL_COAT, NO_ITEM),
    )
}

#[test]
fn box_thief_leaves_the_extra_metal_coat() -> Result<()> {
    capture(
        6,
        (THIEF, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

#[test]
fn box_wild_tackle_leaves_the_metal_coat() -> Result<()> {
    capture(
        6,
        (SPLASH, TACKLE),
        (METAL_COAT, NO_ITEM),
        (METAL_COAT, NO_ITEM),
    )
}

gen3_regression! {
    "A wild Gen3 opponent steals from the player. See docs/regressions.md.",
    #[test]
    fn box_wild_thief_with_an_empty_slot_and_metal_coat() -> Result<()> {
        capture(
            6,
            (SPLASH, THIEF),
            (METAL_COAT, NO_ITEM),
            (
                if crate::GEN == 2 { NO_ITEM } else { METAL_COAT },
                if crate::GEN == 2 { METAL_COAT } else { NO_ITEM },
            ),
        )
    }
}

#[test]
fn box_wild_thief_with_both_items_and_metal_coat() -> Result<()> {
    capture(
        6,
        (SPLASH, THIEF),
        (METAL_COAT, PINK_BOW),
        (METAL_COAT, PINK_BOW),
    )
}

#[test]
fn box_splash_leaves_the_berry() -> Result<()> {
    capture(6, (SPLASH, SPLASH), (NO_ITEM, BERRY), (NO_ITEM, BERRY))
}

#[test]
fn box_tackle_leaves_the_berry() -> Result<()> {
    capture(6, (TACKLE, SPLASH), (NO_ITEM, BERRY), (NO_ITEM, BERRY))
}

#[test]
fn box_tackle_leaves_both_with_berry() -> Result<()> {
    capture(6, (TACKLE, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
}

#[test]
fn box_thief_takes_the_berry() -> Result<()> {
    capture(6, (THIEF, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
}

#[test]
fn box_thief_leaves_the_extra_berry() -> Result<()> {
    capture(6, (THIEF, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
}

#[test]
fn box_wild_tackle_leaves_the_berry() -> Result<()> {
    capture(6, (SPLASH, TACKLE), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
}

gen3_regression! {
    "A wild Gen3 opponent steals from the player. See docs/regressions.md.",
    #[test]
    fn box_wild_thief_with_an_empty_slot_and_berry() -> Result<()> {
        capture(
            6,
            (SPLASH, THIEF),
            (BERRY, NO_ITEM),
            (
                if crate::GEN == 2 { NO_ITEM } else { BERRY },
                if crate::GEN == 2 { BERRY } else { NO_ITEM },
            ),
        )
    }
}

#[test]
fn box_wild_thief_with_both_items_and_berry() -> Result<()> {
    capture(6, (SPLASH, THIEF), (BERRY, PINK_BOW), (BERRY, PINK_BOW))
}

#[test]
fn box_thief_when_both_slots_are_empty() -> Result<()> {
    capture(6, (THIEF, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
}

#[test]
fn box_splash_when_both_slots_are_empty() -> Result<()> {
    capture(6, (SPLASH, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
}

#[test]
fn box_splash_with_only_a_player_item() -> Result<()> {
    capture(
        6,
        (SPLASH, SPLASH),
        (PINK_BOW, NO_ITEM),
        (PINK_BOW, NO_ITEM),
    )
}

#[test]
fn box_splash_leaves_both_items() -> Result<()> {
    capture(
        6,
        (SPLASH, SPLASH),
        (PINK_BOW, METAL_COAT),
        (PINK_BOW, METAL_COAT),
    )
}

gen3_only! {
    #[test]
    fn party_covet_takes_the_metal_coat() -> Result<()> {
        capture(
            5,
            (COVET, SPLASH),
            (NO_ITEM, METAL_COAT),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    fn party_covet_leaves_the_extra_metal_coat() -> Result<()> {
        capture(
            5,
            (COVET, SPLASH),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    #[ignore = "A wild Gen3 opponent steals from the player. See docs/regressions.md."]
    fn party_wild_covet_with_an_empty_slot_and_metal_coat() -> Result<()> {
        capture(
            5,
            (SPLASH, COVET),
            (METAL_COAT, NO_ITEM),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    fn party_wild_covet_with_both_items_and_metal_coat() -> Result<()> {
        capture(
            5,
            (SPLASH, COVET),
            (METAL_COAT, PINK_BOW),
            (METAL_COAT, PINK_BOW),
        )
    }

    #[test]
    fn party_knock_off_preserves_the_metal_coat() -> Result<()> {
        capture(
            5,
            (KNOCK_OFF, SPLASH),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    fn party_wild_knock_off_preserves_the_metal_coat() -> Result<()> {
        capture(
            5,
            (SPLASH, KNOCK_OFF),
            (METAL_COAT, NO_ITEM),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_takes_the_metal_coat() -> Result<()> {
        capture(
            5,
            (TRICK, SPLASH),
            (NO_ITEM, METAL_COAT),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_gives_the_metal_coat() -> Result<()> {
        capture(
            5,
            (TRICK, SPLASH),
            (METAL_COAT, NO_ITEM),
            (NO_ITEM, METAL_COAT),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_exchanges_items_with_metal_coat() -> Result<()> {
        capture(
            5,
            (TRICK, SPLASH),
            (PINK_BOW, METAL_COAT),
            (METAL_COAT, PINK_BOW),
        )
    }

    #[test]
    fn party_wild_trick_leaves_both_items_with_metal_coat() -> Result<()> {
        capture(
            5,
            (SPLASH, TRICK),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    fn party_covet_takes_the_berry() -> Result<()> {
        capture(5, (COVET, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
    }

    #[test]
    fn party_covet_leaves_the_extra_berry() -> Result<()> {
        capture(5, (COVET, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    #[ignore = "A wild Gen3 opponent steals from the player. See docs/regressions.md."]
    fn party_wild_covet_with_an_empty_slot_and_berry() -> Result<()> {
        capture(5, (SPLASH, COVET), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
    }

    #[test]
    fn party_wild_covet_with_both_items_and_berry() -> Result<()> {
        capture(5, (SPLASH, COVET), (BERRY, PINK_BOW), (BERRY, PINK_BOW))
    }

    #[test]
    fn party_knock_off_preserves_the_berry() -> Result<()> {
        capture(5, (KNOCK_OFF, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    fn party_wild_knock_off_preserves_the_berry() -> Result<()> {
        capture(5, (SPLASH, KNOCK_OFF), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_takes_the_berry() -> Result<()> {
        capture(5, (TRICK, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_gives_the_berry() -> Result<()> {
        capture(5, (TRICK, SPLASH), (BERRY, NO_ITEM), (NO_ITEM, BERRY))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn party_trick_exchanges_items_with_berry() -> Result<()> {
        capture(5, (TRICK, SPLASH), (PINK_BOW, BERRY), (BERRY, PINK_BOW))
    }

    #[test]
    fn party_wild_trick_leaves_both_items_with_berry() -> Result<()> {
        capture(5, (SPLASH, TRICK), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    fn party_knock_off_with_no_item() -> Result<()> {
        capture(
            5,
            (KNOCK_OFF, SPLASH),
            (PINK_BOW, NO_ITEM),
            (PINK_BOW, NO_ITEM),
        )
    }

    #[test]
    fn party_trick_with_no_items() -> Result<()> {
        capture(5, (TRICK, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
    }

    #[test]
    fn box_covet_takes_the_metal_coat() -> Result<()> {
        capture(
            6,
            (COVET, SPLASH),
            (NO_ITEM, METAL_COAT),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    fn box_covet_leaves_the_extra_metal_coat() -> Result<()> {
        capture(
            6,
            (COVET, SPLASH),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    #[ignore = "A wild Gen3 opponent steals from the player. See docs/regressions.md."]
    fn box_wild_covet_with_an_empty_slot_and_metal_coat() -> Result<()> {
        capture(
            6,
            (SPLASH, COVET),
            (METAL_COAT, NO_ITEM),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    fn box_wild_covet_with_both_items_and_metal_coat() -> Result<()> {
        capture(
            6,
            (SPLASH, COVET),
            (METAL_COAT, PINK_BOW),
            (METAL_COAT, PINK_BOW),
        )
    }

    #[test]
    fn box_knock_off_preserves_the_metal_coat() -> Result<()> {
        capture(
            6,
            (KNOCK_OFF, SPLASH),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    fn box_wild_knock_off_preserves_the_metal_coat() -> Result<()> {
        capture(
            6,
            (SPLASH, KNOCK_OFF),
            (METAL_COAT, NO_ITEM),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_takes_the_metal_coat() -> Result<()> {
        capture(
            6,
            (TRICK, SPLASH),
            (NO_ITEM, METAL_COAT),
            (METAL_COAT, NO_ITEM),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_gives_the_metal_coat() -> Result<()> {
        capture(
            6,
            (TRICK, SPLASH),
            (METAL_COAT, NO_ITEM),
            (NO_ITEM, METAL_COAT),
        )
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_exchanges_items_with_metal_coat() -> Result<()> {
        capture(
            6,
            (TRICK, SPLASH),
            (PINK_BOW, METAL_COAT),
            (METAL_COAT, PINK_BOW),
        )
    }

    #[test]
    fn box_wild_trick_leaves_both_items_with_metal_coat() -> Result<()> {
        capture(
            6,
            (SPLASH, TRICK),
            (PINK_BOW, METAL_COAT),
            (PINK_BOW, METAL_COAT),
        )
    }

    #[test]
    fn box_covet_takes_the_berry() -> Result<()> {
        capture(6, (COVET, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
    }

    #[test]
    fn box_covet_leaves_the_extra_berry() -> Result<()> {
        capture(6, (COVET, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    #[ignore = "A wild Gen3 opponent steals from the player. See docs/regressions.md."]
    fn box_wild_covet_with_an_empty_slot_and_berry() -> Result<()> {
        capture(6, (SPLASH, COVET), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
    }

    #[test]
    fn box_wild_covet_with_both_items_and_berry() -> Result<()> {
        capture(6, (SPLASH, COVET), (BERRY, PINK_BOW), (BERRY, PINK_BOW))
    }

    #[test]
    fn box_knock_off_preserves_the_berry() -> Result<()> {
        capture(6, (KNOCK_OFF, SPLASH), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    fn box_wild_knock_off_preserves_the_berry() -> Result<()> {
        capture(6, (SPLASH, KNOCK_OFF), (BERRY, NO_ITEM), (BERRY, NO_ITEM))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_takes_the_berry() -> Result<()> {
        capture(6, (TRICK, SPLASH), (NO_ITEM, BERRY), (BERRY, NO_ITEM))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_gives_the_berry() -> Result<()> {
        capture(6, (TRICK, SPLASH), (BERRY, NO_ITEM), (NO_ITEM, BERRY))
    }

    #[test]
    #[ignore = "Gen3 Trick does not exchange held items. See docs/regressions.md."]
    fn box_trick_exchanges_items_with_berry() -> Result<()> {
        capture(6, (TRICK, SPLASH), (PINK_BOW, BERRY), (BERRY, PINK_BOW))
    }

    #[test]
    fn box_wild_trick_leaves_both_items_with_berry() -> Result<()> {
        capture(6, (SPLASH, TRICK), (PINK_BOW, BERRY), (PINK_BOW, BERRY))
    }

    #[test]
    fn box_knock_off_with_no_item() -> Result<()> {
        capture(
            6,
            (KNOCK_OFF, SPLASH),
            (PINK_BOW, NO_ITEM),
            (PINK_BOW, NO_ITEM),
        )
    }

    #[test]
    fn box_trick_with_no_items() -> Result<()> {
        capture(6, (TRICK, SPLASH), (NO_ITEM, NO_ITEM), (NO_ITEM, NO_ITEM))
    }

    // Gen III keeps the item in the party record. Drop below half HP
    // to distinguish suppression from an ordinary, usable Berry.
    fn berry(size: usize, movement: Move, expected: Item) -> Result<()> {
        let mut b = Battle::builder(
            vec![mon(MEW, [movement]); size],
            mon(SNORLAX, [SPLASH]).item(BERRY).hp(80),
        )
        .wild()
        .bag([(MASTER_BALL, 1), (BERRY, 2)])
        .start()?;
        assert_eq!(b.opponent().item, BERRY);
        let t = b.turn(movement, SPLASH)?;
        let hp = t.hits[0].hp_after;
        assert!(hp > 0 && hp < 80 && hp * 2 <= b.opponent().max_hp);
        let t = b.turn(use_item(MASTER_BALL), SPLASH)?;
        assert_eq!(t.after.outcome, Outcome::Caught);
        b.finish()?;
        let target = if size == 6 {
            b.boxed(1, 1)?.expect("boxed member").member
        } else {
            b.party(Player, 6)?
        };
        assert_eq!(target.species, SNORLAX);
        assert_eq!(b.quantity(BERRY)?, 2);
        assert_eq!(target.item, expected);
        if size == 5 {
            assert_eq!(target.hp, if movement == POUND { hp + 10 } else { hp });
        }
        Ok(())
    }
    #[test]
    fn party_low_hp_after_pound() -> Result<()> {
        berry(5, POUND, NO_ITEM)
    }

    #[test]
    #[ignore = "Gen3 lets the Berry activate after Knock Off. See docs/regressions.md."]
    fn party_low_hp_after_knock_off() -> Result<()> {
        berry(5, KNOCK_OFF, BERRY)
    }

    #[test]
    fn box_low_hp_after_pound() -> Result<()> {
        berry(6, POUND, NO_ITEM)
    }

    #[test]
    #[ignore = "Gen3 lets the Berry activate after Knock Off. See docs/regressions.md."]
    fn box_low_hp_after_knock_off() -> Result<()> {
        berry(6, KNOCK_OFF, BERRY)
    }
}
