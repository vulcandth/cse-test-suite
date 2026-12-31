//! Both gate scripts bypass the box test for an incomplete party.
//! Otherwise a visible slot must be available to receive the entry.
use super::*;

fn gate(route: u8, size: usize, free: u16, expected: bool) -> Result<()> {
    let mut b = Battle::builder(vec![lead(); size], target())
        .wild()
        .roster()?;
    b.free_box_slots(free)?;
    assert_eq!(b.contest_gate(route)?, expected);
    Ok(())
}
#[test]
fn route_35_party_of_5_with_0_free() -> Result<()> {
    gate(35, 5, 0, true)
}

#[test]
fn route_35_party_of_6_with_300_free() -> Result<()> {
    gate(35, 6, 300, true)
}

#[test]
fn route_35_party_of_6_with_281_free() -> Result<()> {
    gate(35, 6, 281, true)
}

#[test]
fn route_35_party_of_6_with_280_free() -> Result<()> {
    gate(35, 6, 280, true)
}

#[test]
fn route_35_party_of_6_with_20_free() -> Result<()> {
    gate(35, 6, 20, true)
}

#[test]
fn route_35_party_of_6_with_1_free() -> Result<()> {
    gate(35, 6, 1, true)
}

#[test]
fn route_35_party_of_6_with_0_free() -> Result<()> {
    gate(35, 6, 0, false)
}

#[test]
fn route_36_party_of_5_with_0_free() -> Result<()> {
    gate(36, 5, 0, true)
}

#[test]
fn route_36_party_of_6_with_300_free() -> Result<()> {
    gate(36, 6, 300, true)
}

#[test]
fn route_36_party_of_6_with_281_free() -> Result<()> {
    gate(36, 6, 281, true)
}

#[test]
fn route_36_party_of_6_with_280_free() -> Result<()> {
    gate(36, 6, 280, true)
}

#[test]
fn route_36_party_of_6_with_20_free() -> Result<()> {
    gate(36, 6, 20, true)
}

#[test]
fn route_36_party_of_6_with_1_free() -> Result<()> {
    gate(36, 6, 1, true)
}

#[test]
fn route_36_party_of_6_with_0_free() -> Result<()> {
    gate(36, 6, 0, false)
}

fn leave(hp: u16, accepted: bool) -> Result<()> {
    let mut b = Battle::builder(
        [mon(BLISSEY, [SPLASH]).level(100), mon(PIKACHU, [GROWL])],
        target(),
    )
    .wild()
    .roster()?;
    b.put_word("wPartyMon1HP", hp)?;
    let before = b.read::<3>("wPartySpecies")?;
    b.call("ContestDropOffMons")?;
    assert_eq!(b.byte("wScriptVar")?, u8::from(!accepted));
    if accepted {
        assert_eq!(b.byte("wPartyCount")?, 1);
        assert_eq!(b.read::<2>("wPartySpecies")?, [before[0], 0xff]);
        assert_eq!(b.byte("wBugContestSecondPartySpecies")?, before[1]);
        b.call("ContestReturnMons")?;
    }
    assert_eq!(b.byte("wPartyCount")?, 2);
    assert_eq!(b.read("wPartySpecies")?, before);
    assert_eq!(b.word("wPartyMon1HP")?, hp);
    Ok(())
}

#[test]
fn a_fainted_lead_leaves_the_party_intact() -> Result<()> {
    leave(0, false)
}

#[test]
fn a_lead_with_one_hp_can_enter() -> Result<()> {
    leave(1, true)
}

#[test]
fn a_lead_with_256_hp_can_enter() -> Result<()> {
    leave(256, true)
}
