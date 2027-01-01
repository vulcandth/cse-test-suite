//! Check delivery at the party limit and each step of the hatch countdown.
use super::*;
use cse_test_suite::Side::Player;

fn cycles(reverse: bool, s: Species, n: u8) -> Result<()> {
    let mut b = start(reverse, mother(s, [TACKLE]), father(s, [TACKLE]))?;
    assert_eq!(receive(&mut b)?, s);
    let lead = b.party_member(Player, 1)?;
    assert_eq!(b.byte("wPartyMon2Happiness")?, n);
    for left in (0..n).rev() {
        let cpu = b.call("DoEggStep")?;
        assert_eq!(b.byte("wPartyMon2Happiness")?, left);
        assert_eq!(cpu.f & 0x80 == 0, left == 0);
    }
    assert_eq!(b.party_member(Player, 1)?, lead);
    Ok(())
}

orders!(eevee_hatch_countdown, cycles(EEVEE, 35));
orders!(squirtle_hatch_countdown, cycles(SQUIRTLE, 20));
orders!(bulbasaur_hatch_countdown, cycles(BULBASAUR, 20));
orders!(charmander_hatch_countdown, cycles(CHARMANDER, 20));
orders!(magikarp_hatch_countdown, cycles(MAGIKARP, 5));

pub(super) fn fill_party(b: &mut Emulator, count: u8) -> Result<()> {
    // Fill the party up to the requested count before coming back for the Egg.
    let id = b.byte("wPartyMon1Species")?;
    for n in 2..=count {
        b.set("wMonType", 0)?;
        b.set("wBattleMode", 0)?;
        b.set("wCurPartySpecies", id)?;
        b.set("wCurPartyLevel", 20 + n)?;
        b.call("TryAddMonToParty")?;
        assert_eq!(b.byte("wPartyCount")?, n);
    }
    Ok(())
}

fn space(reverse: bool, count: u8) -> Result<()> {
    let mut b = start(reverse, mother(EEVEE, [TACKLE]), father(EEVEE, [TACKLE]))?;
    fill_party(&mut b, count)?;
    if count == 5 {
        assert_eq!(b.call("DayCare_GiveEgg")?.f & 0x10, 0);
        assert_eq!(b.byte("wPartyCount")?, 6);
        assert_eq!(&b.read::<7>("wPartySpecies")?[5..], &[0xfd, 0xff]);
        assert_eq!(b.species_at("wPartyMon6Species")?, EEVEE);
        assert_eq!(b.word("wPartyMon6HP")?, 0);
        return Ok(());
    }
    let list = b.read::<7>("wPartySpecies")?;
    let members = (1..=6)
        .map(|i| b.party_member(Player, i))
        .collect::<Result<Vec<_>>>()?;
    assert_ne!(b.call("DayCare_GiveEgg")?.f & 0x10, 0);
    assert_eq!(b.byte("wPartyCount")?, 6);
    assert_eq!(b.read::<7>("wPartySpecies")?, list);
    for (i, m) in (1..=6).zip(members) {
        assert_eq!(b.party_member(Player, i)?, m);
    }
    Ok(())
}

orders!(one_slot_for_an_egg, space(5));
orders!(no_room_for_an_egg, space(6));
