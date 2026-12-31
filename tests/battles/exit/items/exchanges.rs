//! Ordinary trainers and wild Pokémon can leave an item with the player.
//! A knocked-off item is suppressed only for the current battle.
use super::*;

#[derive(Clone, Copy)]
enum Exit {
    Victory,
    WildVictory,
    Escape,
}
use Exit::*;

fn play_to_exit(b: &mut Battle, end: Exit) -> Result<()> {
    let (action, expected) = match end {
        Victory | WildVictory => (DRAGON_RAGE.into(), Outcome::Won),
        Escape => (Run, Outcome::Escaped),
    };
    assert_eq!(b.turn(action, SPLASH)?.after.outcome, expected);
    b.finish()?;
    closed(b)
}

fn exchange(first: Move, end: Exit) -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [first, DRAGON_RAGE]).item(PINK_BOW),
        mon(SNORLAX, [SPLASH]).item(METAL_COAT).hp(40),
    )
    .bag([(PINK_BOW, 3), (METAL_COAT, 2)]);
    let mut b = if matches!(end, Victory) {
        setup
    } else {
        setup.wild()
    }
    .start()?;
    let t = b.turn(first, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    play_to_exit(&mut b, end)?;
    assert_eq!(b.quantity(PINK_BOW)?, 3);
    assert_eq!(b.quantity(METAL_COAT)?, 2);
    assert_eq!(
        b.party(Player, 1)?.item,
        if first == TRICK { METAL_COAT } else { PINK_BOW }
    );
    Ok(())
}

fn berry(hit: Move, end: Exit) -> Result<()> {
    let setup = Battle::builder(
        mon(EEVEE, [SPLASH, DRAGON_RAGE]).hp(66).item(BERRY),
        mon(MEW, [hit, SPLASH]).hp(40),
    );
    let mut b = if matches!(end, Victory) {
        setup
    } else {
        setup.wild()
    }
    .start()?;
    let t = b.turn(SPLASH, hit)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert!(t.hits[0].hp_after > 0 && t.hits[0].hp_after <= 65);
    if matches!(end, Escape) {
        b.escape_roll(0);
    }
    play_to_exit(&mut b, end)?;
    assert_eq!(b.quantity(BERRY)?, 0);
    assert_eq!(
        b.party(Player, 1)?.item,
        if hit == KNOCK_OFF { BERRY } else { NO_ITEM }
    );
    Ok(())
}

macro_rules! ending {
    ($name:ident, $end:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn splash_leaves_the_pink_bow() -> Result<()> {
                exchange(SPLASH, $end)
            }

            #[test]
            #[ignore = "Trick leaves the original holder unchanged. See docs/regressions.md."]
            fn trick_leaves_the_metal_coat() -> Result<()> {
                exchange(TRICK, $end)
            }

            #[test]
            fn a_regular_hit_spends_the_berry() -> Result<()> {
                berry(POUND, $end)
            }

            #[test]
            #[ignore = "Knock Off leaves the Berry usable. See docs/regressions.md."]
            fn knock_off_preserves_the_berry() -> Result<()> {
                berry(KNOCK_OFF, $end)
            }
        }
    };
}

ending!(trainer_win, Victory);
ending!(wild_win, WildVictory);
ending!(escape, Escape);
