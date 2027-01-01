//! Follow the Egg offer through the Route 34 flag change.
use super::*;
use cse_test_suite::{Rom, Side::Player};

fn ready(reverse: bool) -> Result<Emulator> {
    // Both know Flail so the choice of parent cannot hide a script error.
    start(reverse, mother(EEVEE, [FLAIL]), father(EEVEE, [FLAIL]))
}

fn accept(reverse: bool) -> Result<()> {
    let mut b = ready(reverse)?;
    let lead = b.party_member(Player, 1)?;
    for slot in 2..=3 {
        b.day_care_offer(true)?;
        assert_eq!(b.byte("wPartyCount")?, slot);
        assert_eq!(b.party_member(Player, 1)?, lead);
        assert_eq!(b.species_at(&format!("wPartyMon{slot}Species"))?, EEVEE);
        assert_eq!(b.word(&format!("wPartyMon{slot}HP"))?, 0);
        assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), WAITING);
        assert!(b.byte("wStepsToEgg")? >= 150);
        if slot == 2 {
            b.set("wStepsToEgg", 1)?;
            b.day_care_roll(0)?;
        }
    }
    assert_eq!(&b.read::<4>("wPartySpecies")?[1..], &[0xfd, 0xfd, 0xff]);
    assert_eq!(attacks(&b)?, [TACKLE, TAIL_WHIP, FLAIL]);
    assert_eq!(
        b.read::<4>("wPartyMon3Moves")?,
        b.read::<4>("wPartyMon2Moves")?
    );
    Ok(())
}
orders!(accept_two_eggs_from_the_same_parents, accept());

fn retry(reverse: bool) -> Result<()> {
    let mut b = ready(reverse)?;
    party::fill_party(&mut b, 6)?;
    let before = b.read::<7>("wPartySpecies")?;
    b.day_care_offer(true)?;
    assert_eq!(b.byte("wPartyCount")?, 6);
    assert_eq!(b.read::<7>("wPartySpecies")?, before);
    assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), HAS_EGG);
    // Remove the last member with the appropriate game routine.
    b.set("wCurPartyMon", 5)?;
    if Rom::configured(crate::PROFILE)?
        .symbol("RemoveMonFromParty")
        .is_ok()
    {
        b.call("RemoveMonFromParty")?;
    } else {
        b.set("wPokemonWithdrawDepositParameter", 0)?;
        b.call("RemoveMonFromPartyOrBox")?;
    }
    assert_eq!(b.byte("wPartyCount")?, 5);
    b.day_care_offer(true)?;
    assert_eq!(b.byte("wPartyCount")?, 6);
    assert_eq!(b.species_at("wPartyMon6Species")?, EEVEE);
    assert_eq!(&b.read::<7>("wPartySpecies")?[5..], &[0xfd, 0xff]);
    assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), WAITING);
    Ok(())
}
orders!(full_party_then_make_room, retry());

fn decline(reverse: bool, restart: bool) -> Result<()> {
    let mut b = ready(reverse)?;
    let lead = b.party_member(Player, 1)?;
    b.day_care_offer(false)?;
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.party_member(Player, 1)?, lead);
    assert_eq!(b.byte("wDayCareMan")? & HAS_EGG, 0);

    if restart {
        // The same two parents are still compatible when explicitly restarted.
        b.call("DayCare_InitBreeding")?;
    }
    if b.byte("wDayCareMan")? & WAITING != 0 {
        b.set("wStepsToEgg", 1)?;
        b.day_care_roll(0)?;
    } else {
        // A complete counter cycle cannot help a stopped pair.
        let counter = b.byte("wStepsToEgg")?;
        for _ in 0..256 {
            b.call("DayCareStep")?;
        }
        assert_eq!(b.byte("wStepsToEgg")?, counter);
        assert_eq!(b.byte("wDayCareMan")? & WAITING, 0);
    }
    // Crystal leaves the pair stopped. Emerald allows another Egg.
    let has_egg = b.byte("wDayCareMan")? & HAS_EGG != 0;
    assert_eq!(has_egg, restart || GEN == 3);
    if has_egg {
        b.day_care_offer(true)?;
        assert_eq!(b.byte("wPartyCount")?, 2);
        assert_eq!(b.species_at("wPartyMon2Species")?, EEVEE);
        assert_eq!(attacks(&b)?, [TACKLE, TAIL_WHIP, FLAIL]);
    }
    Ok(())
}

orders!(restart_after_declining, decline(true));
orders!(
    decline_and_keep_the_same_parents,
    decline(false),
    ignore_gen3 = "Declining the Egg stops subsequent breeding checks. See docs/regressions.md."
);
