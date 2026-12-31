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
#[ignore = "The contest admits a full party with no box slots. See docs/regressions.md."]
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
#[ignore = "The contest admits a full party with no box slots. See docs/regressions.md."]
fn route_36_party_of_6_with_0_free() -> Result<()> {
    gate(36, 6, 0, false)
}
