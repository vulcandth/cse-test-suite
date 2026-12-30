use super::*;
use crate::support::capture::success;

fn entry(species: Species) -> BattleBuilder {
    Battle::builder(lead().level(100), mon(species, [SPLASH]))
        .wild()
        .bag([(POKE_BALL, 2)])
}

fn owned(b: &Battle) -> Result<usize> {
    let limit = if crate::GEN == 2 { 251 } else { 386 };
    let mut count = 0;
    for &mon in &Species::ALL[..limit] {
        if b.caught(mon)? {
            count += 1;
        }
    }
    Ok(count)
}

fn registration(target: Species, previous: bool, dex: bool, capture: bool) -> Result<()> {
    let mut builder = entry(target);
    if previous {
        builder = builder.caught_before();
    }
    if dex {
        builder = builder.pokedex();
    }
    let mut b = builder.start()?;
    assert!(b.seen(target)?);
    assert_eq!(b.caught(target)?, previous);
    let t = if capture {
        success(&mut b, POKE_BALL)?
    } else {
        b.turn(use_item(POKE_BALL), SPLASH)?
    };
    assert_eq!(
        t.messages.contains("NewDexData"),
        capture && dex && !previous
    );
    assert_eq!(b.caught(target)?, previous || capture);
    assert_eq!(owned(&b)?, usize::from(previous || capture));
    if !capture {
        let leave = b.turn(Run, SPLASH)?;
        assert_eq!(leave.after.outcome, Outcome::Escaped);
    }
    b.finish()?;
    assert!(b.seen(target)?);
    assert_eq!(b.caught(target)?, previous || capture);
    assert_eq!(owned(&b)?, usize::from(previous || capture));
    Ok(())
}
fn adjacent(target: Species, other: Species, previous: bool) -> Result<()> {
    let mut setup = entry(target).pokedex();
    if previous {
        setup = setup.registered([other]);
    }
    let mut b = setup.start()?;
    assert!(b.seen(target)? && !b.caught(target)?);
    assert_eq!((b.seen(other)?, b.caught(other)?), (previous, previous));
    let t = success(&mut b, POKE_BALL)?;
    t.messages
        .assert_order(&["GotchaMonWasCaught", "NewDexData", "AskGiveNickname"]);
    assert_eq!(b.party(Player, 2)?.species, target);
    assert_eq!((b.seen(other)?, b.caught(other)?), (previous, previous));
    assert!(b.seen(target)? && b.caught(target)?);
    assert_eq!(owned(&b)?, 1 + usize::from(previous));
    Ok(())
}

#[test]
fn trainer_lead_seen_only() -> Result<()> {
    let b = Battle::new(lead(), target())?;
    assert!(b.seen(EEVEE)? && !b.caught(EEVEE)?);
    Ok(())
}
#[test]
fn reserve_seen_on_entry() -> Result<()> {
    let mut b = Battle::new(lead(), [target(), mon(VULPIX, [SPLASH])])?;
    assert!(!b.seen(VULPIX)?);
    b.turn(SPLASH, switch(2))?;
    assert!(b.seen(VULPIX)? && !b.caught(VULPIX)?);
    Ok(())
}
#[test]
fn a_duplicate_entry_counts_once() -> Result<()> {
    let b = entry(EEVEE).registered([VULPIX, VULPIX]).start()?;
    assert_eq!(owned(&b)?, 1);
    assert!(!b.caught(EEVEE)?);
    Ok(())
}
#[test]
fn two_species_count_twice() -> Result<()> {
    let b = entry(EEVEE).registered([VULPIX, PIKACHU]).start()?;
    assert_eq!(owned(&b)?, 2);
    assert!(b.seen(VULPIX)? && b.seen(PIKACHU)?);
    Ok(())
}
#[test]
fn escape_before_a_throw() -> Result<()> {
    let mut b = entry(EEVEE).start()?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    assert_eq!(b.quantity(POKE_BALL)?, 2);
    assert!(!b.caught(EEVEE)?);
    Ok(())
}
#[test]
fn eevee_new_without_dex_escaped() -> Result<()> {
    registration(EEVEE, false, false, false)
}

#[test]
fn eevee_new_without_dex_caught() -> Result<()> {
    registration(EEVEE, false, false, true)
}

#[test]
fn eevee_new_with_dex_escaped() -> Result<()> {
    registration(EEVEE, false, true, false)
}

#[test]
fn eevee_new_with_dex_caught() -> Result<()> {
    registration(EEVEE, false, true, true)
}

#[test]
fn eevee_repeat_without_dex_escaped() -> Result<()> {
    registration(EEVEE, true, false, false)
}

#[test]
fn eevee_repeat_without_dex_caught() -> Result<()> {
    registration(EEVEE, true, false, true)
}

#[test]
fn eevee_repeat_with_dex_escaped() -> Result<()> {
    registration(EEVEE, true, true, false)
}

#[test]
fn eevee_repeat_with_dex_caught() -> Result<()> {
    registration(EEVEE, true, true, true)
}

#[test]
fn bulbasaur_new_without_dex_escaped() -> Result<()> {
    registration(BULBASAUR, false, false, false)
}

#[test]
fn bulbasaur_new_without_dex_caught() -> Result<()> {
    registration(BULBASAUR, false, false, true)
}

#[test]
fn bulbasaur_new_with_dex_escaped() -> Result<()> {
    registration(BULBASAUR, false, true, false)
}

#[test]
fn bulbasaur_new_with_dex_caught() -> Result<()> {
    registration(BULBASAUR, false, true, true)
}

#[test]
fn bulbasaur_repeat_without_dex_escaped() -> Result<()> {
    registration(BULBASAUR, true, false, false)
}

#[test]
fn bulbasaur_repeat_without_dex_caught() -> Result<()> {
    registration(BULBASAUR, true, false, true)
}

#[test]
fn bulbasaur_repeat_with_dex_escaped() -> Result<()> {
    registration(BULBASAUR, true, true, false)
}

#[test]
fn bulbasaur_repeat_with_dex_caught() -> Result<()> {
    registration(BULBASAUR, true, true, true)
}

#[test]
fn celebi_new_without_dex_escaped() -> Result<()> {
    registration(CELEBI, false, false, false)
}

#[test]
fn celebi_new_without_dex_caught() -> Result<()> {
    registration(CELEBI, false, false, true)
}

#[test]
fn celebi_new_with_dex_escaped() -> Result<()> {
    registration(CELEBI, false, true, false)
}

#[test]
fn celebi_new_with_dex_caught() -> Result<()> {
    registration(CELEBI, false, true, true)
}

#[test]
fn celebi_repeat_without_dex_escaped() -> Result<()> {
    registration(CELEBI, true, false, false)
}

#[test]
fn celebi_repeat_without_dex_caught() -> Result<()> {
    registration(CELEBI, true, false, true)
}

#[test]
fn celebi_repeat_with_dex_escaped() -> Result<()> {
    registration(CELEBI, true, true, false)
}

#[test]
fn celebi_repeat_with_dex_caught() -> Result<()> {
    registration(CELEBI, true, true, true)
}

gen3_only! {
    #[test]
    fn torchic_new_without_dex_escaped() -> Result<()> {
        registration(TORCHIC, false, false, false)
    }

    #[test]
    fn torchic_new_without_dex_caught() -> Result<()> {
        registration(TORCHIC, false, false, true)
    }

    #[test]
    fn torchic_new_with_dex_escaped() -> Result<()> {
        registration(TORCHIC, false, true, false)
    }

    #[test]
    fn torchic_new_with_dex_caught() -> Result<()> {
        registration(TORCHIC, false, true, true)
    }

    #[test]
    fn torchic_repeat_without_dex_escaped() -> Result<()> {
        registration(TORCHIC, true, false, false)
    }

    #[test]
    fn torchic_repeat_without_dex_caught() -> Result<()> {
        registration(TORCHIC, true, false, true)
    }

    #[test]
    fn torchic_repeat_with_dex_escaped() -> Result<()> {
        registration(TORCHIC, true, true, false)
    }

    #[test]
    fn torchic_repeat_with_dex_caught() -> Result<()> {
        registration(TORCHIC, true, true, true)
    }

    #[test]
    fn combusken_new_without_dex_escaped() -> Result<()> {
        registration(COMBUSKEN, false, false, false)
    }

    #[test]
    fn combusken_new_without_dex_caught() -> Result<()> {
        registration(COMBUSKEN, false, false, true)
    }

    #[test]
    fn combusken_new_with_dex_escaped() -> Result<()> {
        registration(COMBUSKEN, false, true, false)
    }

    #[test]
    fn combusken_new_with_dex_caught() -> Result<()> {
        registration(COMBUSKEN, false, true, true)
    }

    #[test]
    fn combusken_repeat_without_dex_escaped() -> Result<()> {
        registration(COMBUSKEN, true, false, false)
    }

    #[test]
    fn combusken_repeat_without_dex_caught() -> Result<()> {
        registration(COMBUSKEN, true, false, true)
    }

    #[test]
    fn combusken_repeat_with_dex_escaped() -> Result<()> {
        registration(COMBUSKEN, true, true, false)
    }

    #[test]
    fn combusken_repeat_with_dex_caught() -> Result<()> {
        registration(COMBUSKEN, true, true, true)
    }

    #[test]
    fn blaziken_new_without_dex_escaped() -> Result<()> {
        registration(BLAZIKEN, false, false, false)
    }

    #[test]
    fn blaziken_new_without_dex_caught() -> Result<()> {
        registration(BLAZIKEN, false, false, true)
    }

    #[test]
    fn blaziken_new_with_dex_escaped() -> Result<()> {
        registration(BLAZIKEN, false, true, false)
    }

    #[test]
    fn blaziken_new_with_dex_caught() -> Result<()> {
        registration(BLAZIKEN, false, true, true)
    }

    #[test]
    fn blaziken_repeat_without_dex_escaped() -> Result<()> {
        registration(BLAZIKEN, true, false, false)
    }

    #[test]
    fn blaziken_repeat_without_dex_caught() -> Result<()> {
        registration(BLAZIKEN, true, false, true)
    }

    #[test]
    fn blaziken_repeat_with_dex_escaped() -> Result<()> {
        registration(BLAZIKEN, true, true, false)
    }

    #[test]
    fn blaziken_repeat_with_dex_caught() -> Result<()> {
        registration(BLAZIKEN, true, true, true)
    }

    #[test]
    fn deoxys_new_without_dex_escaped() -> Result<()> {
        registration(DEOXYS, false, false, false)
    }

    #[test]
    fn deoxys_new_without_dex_caught() -> Result<()> {
        registration(DEOXYS, false, false, true)
    }

    #[test]
    fn deoxys_new_with_dex_escaped() -> Result<()> {
        registration(DEOXYS, false, true, false)
    }

    #[test]
    fn deoxys_new_with_dex_caught() -> Result<()> {
        registration(DEOXYS, false, true, true)
    }

    #[test]
    fn deoxys_repeat_without_dex_escaped() -> Result<()> {
        registration(DEOXYS, true, false, false)
    }

    #[test]
    fn deoxys_repeat_without_dex_caught() -> Result<()> {
        registration(DEOXYS, true, false, true)
    }

    #[test]
    fn deoxys_repeat_with_dex_escaped() -> Result<()> {
        registration(DEOXYS, true, true, false)
    }

    #[test]
    fn deoxys_repeat_with_dex_caught() -> Result<()> {
        registration(DEOXYS, true, true, true)
    }
}
#[test]
fn bulbasaur_with_unseen_ivysaur() -> Result<()> {
    adjacent(BULBASAUR, IVYSAUR, false)
}

#[test]
fn bulbasaur_with_registered_ivysaur() -> Result<()> {
    adjacent(BULBASAUR, IVYSAUR, true)
}

#[test]
fn ivysaur_with_unseen_bulbasaur() -> Result<()> {
    adjacent(IVYSAUR, BULBASAUR, false)
}

#[test]
fn ivysaur_with_registered_bulbasaur() -> Result<()> {
    adjacent(IVYSAUR, BULBASAUR, true)
}

#[test]
fn wartortle_with_unseen_blastoise() -> Result<()> {
    adjacent(WARTORTLE, BLASTOISE, false)
}

#[test]
fn wartortle_with_registered_blastoise() -> Result<()> {
    adjacent(WARTORTLE, BLASTOISE, true)
}

#[test]
fn blastoise_with_unseen_wartortle() -> Result<()> {
    adjacent(BLASTOISE, WARTORTLE, false)
}

#[test]
fn blastoise_with_registered_wartortle() -> Result<()> {
    adjacent(BLASTOISE, WARTORTLE, true)
}

#[test]
fn celebi_with_unseen_ho_oh() -> Result<()> {
    adjacent(CELEBI, HO_OH, false)
}

#[test]
fn celebi_with_registered_ho_oh() -> Result<()> {
    adjacent(CELEBI, HO_OH, true)
}

#[test]
fn ho_oh_with_unseen_celebi() -> Result<()> {
    adjacent(HO_OH, CELEBI, false)
}

#[test]
fn ho_oh_with_registered_celebi() -> Result<()> {
    adjacent(HO_OH, CELEBI, true)
}

gen3_only! {
    #[test]
    fn torchic_with_unseen_combusken() -> Result<()> {
        adjacent(TORCHIC, COMBUSKEN, false)
    }

    #[test]
    fn torchic_with_registered_combusken() -> Result<()> {
        adjacent(TORCHIC, COMBUSKEN, true)
    }

    #[test]
    fn combusken_with_unseen_torchic() -> Result<()> {
        adjacent(COMBUSKEN, TORCHIC, false)
    }

    #[test]
    fn combusken_with_registered_torchic() -> Result<()> {
        adjacent(COMBUSKEN, TORCHIC, true)
    }

    #[test]
    fn combusken_with_unseen_blaziken() -> Result<()> {
        adjacent(COMBUSKEN, BLAZIKEN, false)
    }

    #[test]
    fn combusken_with_registered_blaziken() -> Result<()> {
        adjacent(COMBUSKEN, BLAZIKEN, true)
    }

    #[test]
    fn blaziken_with_unseen_combusken() -> Result<()> {
        adjacent(BLAZIKEN, COMBUSKEN, false)
    }

    #[test]
    fn blaziken_with_registered_combusken() -> Result<()> {
        adjacent(BLAZIKEN, COMBUSKEN, true)
    }

    #[test]
    fn blaziken_with_unseen_bulbasaur() -> Result<()> {
        adjacent(BLAZIKEN, BULBASAUR, false)
    }

    #[test]
    fn blaziken_with_registered_bulbasaur() -> Result<()> {
        adjacent(BLAZIKEN, BULBASAUR, true)
    }

    #[test]
    fn bulbasaur_with_unseen_blaziken() -> Result<()> {
        adjacent(BULBASAUR, BLAZIKEN, false)
    }

    #[test]
    fn bulbasaur_with_registered_blaziken() -> Result<()> {
        adjacent(BULBASAUR, BLAZIKEN, true)
    }

    #[test]
    fn deoxys_with_unseen_gyarados() -> Result<()> {
        adjacent(DEOXYS, GYARADOS, false)
    }

    #[test]
    fn deoxys_with_registered_gyarados() -> Result<()> {
        adjacent(DEOXYS, GYARADOS, true)
    }

    #[test]
    fn gyarados_with_unseen_deoxys() -> Result<()> {
        adjacent(GYARADOS, DEOXYS, false)
    }

    #[test]
    fn gyarados_with_registered_deoxys() -> Result<()> {
        adjacent(GYARADOS, DEOXYS, true)
    }

    #[test]
    fn jirachi_with_unseen_magikarp() -> Result<()> {
        adjacent(JIRACHI, MAGIKARP, false)
    }

    #[test]
    fn jirachi_with_registered_magikarp() -> Result<()> {
        adjacent(JIRACHI, MAGIKARP, true)
    }

    #[test]
    fn magikarp_with_unseen_jirachi() -> Result<()> {
        adjacent(MAGIKARP, JIRACHI, false)
    }

    #[test]
    fn magikarp_with_registered_jirachi() -> Result<()> {
        adjacent(MAGIKARP, JIRACHI, true)
    }
}
