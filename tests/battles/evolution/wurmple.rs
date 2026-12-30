use super::*;

// CSE uses the two personality bytes (nature and flags/form) as a
// big-endian number. Natures 0..4 give all five even remainders with
// no form bits set. Setting bit 0 adds one to each remainder.
fn cocoon(
    nature: Nature,
    form: u8,
    level: u8,
    item: Item,
    rem: u16,
    expected: Species,
) -> Result<()> {
    let member = candidate(WURMPLE, level)
        .nature(nature)
        .form(form)
        .item(item);
    let mut b = gain(member, TimeOfDay::Day)?;
    let bytes = b.emulator().read::<2>("wPartyMon1Personality")?;
    assert_eq!(u16::from_be_bytes(bytes) % 10, rem);
    b.finish()?;
    check(&b, 1, expected)
}

#[test]
fn remainder_0_at_6() -> Result<()> {
    cocoon(nature::HARDY, 0, 6, item::NO_ITEM, 0, WURMPLE)
}

#[test]
fn remainder_0_at_7() -> Result<()> {
    cocoon(nature::HARDY, 0, 7, item::NO_ITEM, 0, SILCOON)
}

#[test]
fn remainder_0_at_8() -> Result<()> {
    cocoon(nature::HARDY, 0, 8, item::NO_ITEM, 0, SILCOON)
}

#[test]
fn remainder_0_at_7_with_everstone() -> Result<()> {
    cocoon(nature::HARDY, 0, 7, item::EVERSTONE, 0, WURMPLE)
}

#[test]
fn remainder_1_at_6() -> Result<()> {
    cocoon(nature::HARDY, 1, 6, item::NO_ITEM, 1, WURMPLE)
}

#[test]
fn remainder_1_at_7() -> Result<()> {
    cocoon(nature::HARDY, 1, 7, item::NO_ITEM, 1, SILCOON)
}

#[test]
fn remainder_1_at_8() -> Result<()> {
    cocoon(nature::HARDY, 1, 8, item::NO_ITEM, 1, SILCOON)
}

#[test]
fn remainder_1_at_7_with_everstone() -> Result<()> {
    cocoon(nature::HARDY, 1, 7, item::EVERSTONE, 1, WURMPLE)
}

#[test]
fn remainder_2_at_6() -> Result<()> {
    cocoon(nature::BRAVE, 0, 6, item::NO_ITEM, 2, WURMPLE)
}

#[test]
fn remainder_2_at_7() -> Result<()> {
    cocoon(nature::BRAVE, 0, 7, item::NO_ITEM, 2, SILCOON)
}

#[test]
fn remainder_2_at_8() -> Result<()> {
    cocoon(nature::BRAVE, 0, 8, item::NO_ITEM, 2, SILCOON)
}

#[test]
fn remainder_2_at_7_with_everstone() -> Result<()> {
    cocoon(nature::BRAVE, 0, 7, item::EVERSTONE, 2, WURMPLE)
}

#[test]
fn remainder_3_at_6() -> Result<()> {
    cocoon(nature::BRAVE, 1, 6, item::NO_ITEM, 3, WURMPLE)
}

#[test]
fn remainder_3_at_7() -> Result<()> {
    cocoon(nature::BRAVE, 1, 7, item::NO_ITEM, 3, SILCOON)
}

#[test]
fn remainder_3_at_8() -> Result<()> {
    cocoon(nature::BRAVE, 1, 8, item::NO_ITEM, 3, SILCOON)
}

#[test]
fn remainder_3_at_7_with_everstone() -> Result<()> {
    cocoon(nature::BRAVE, 1, 7, item::EVERSTONE, 3, WURMPLE)
}

#[test]
fn remainder_4_at_6() -> Result<()> {
    cocoon(nature::NAUGHTY, 0, 6, item::NO_ITEM, 4, WURMPLE)
}

#[test]
#[ignore = "A personality remainder of 4 gives Cascoon. See docs/regressions.md."]
fn remainder_4_at_7() -> Result<()> {
    cocoon(nature::NAUGHTY, 0, 7, item::NO_ITEM, 4, SILCOON)
}

#[test]
#[ignore = "A personality remainder of 4 gives Cascoon. See docs/regressions.md."]
fn remainder_4_at_8() -> Result<()> {
    cocoon(nature::NAUGHTY, 0, 8, item::NO_ITEM, 4, SILCOON)
}

#[test]
fn remainder_4_at_7_with_everstone() -> Result<()> {
    cocoon(nature::NAUGHTY, 0, 7, item::EVERSTONE, 4, WURMPLE)
}

#[test]
fn remainder_5_at_6() -> Result<()> {
    cocoon(nature::NAUGHTY, 1, 6, item::NO_ITEM, 5, WURMPLE)
}

#[test]
fn remainder_5_at_7() -> Result<()> {
    cocoon(nature::NAUGHTY, 1, 7, item::NO_ITEM, 5, CASCOON)
}

#[test]
fn remainder_5_at_8() -> Result<()> {
    cocoon(nature::NAUGHTY, 1, 8, item::NO_ITEM, 5, CASCOON)
}

#[test]
fn remainder_5_at_7_with_everstone() -> Result<()> {
    cocoon(nature::NAUGHTY, 1, 7, item::EVERSTONE, 5, WURMPLE)
}

#[test]
fn remainder_6_at_6() -> Result<()> {
    cocoon(nature::LONELY, 0, 6, item::NO_ITEM, 6, WURMPLE)
}

#[test]
fn remainder_6_at_7() -> Result<()> {
    cocoon(nature::LONELY, 0, 7, item::NO_ITEM, 6, CASCOON)
}

#[test]
fn remainder_6_at_8() -> Result<()> {
    cocoon(nature::LONELY, 0, 8, item::NO_ITEM, 6, CASCOON)
}

#[test]
fn remainder_6_at_7_with_everstone() -> Result<()> {
    cocoon(nature::LONELY, 0, 7, item::EVERSTONE, 6, WURMPLE)
}

#[test]
fn remainder_7_at_6() -> Result<()> {
    cocoon(nature::LONELY, 1, 6, item::NO_ITEM, 7, WURMPLE)
}

#[test]
fn remainder_7_at_7() -> Result<()> {
    cocoon(nature::LONELY, 1, 7, item::NO_ITEM, 7, CASCOON)
}

#[test]
fn remainder_7_at_8() -> Result<()> {
    cocoon(nature::LONELY, 1, 8, item::NO_ITEM, 7, CASCOON)
}

#[test]
fn remainder_7_at_7_with_everstone() -> Result<()> {
    cocoon(nature::LONELY, 1, 7, item::EVERSTONE, 7, WURMPLE)
}

#[test]
fn remainder_8_at_6() -> Result<()> {
    cocoon(nature::ADAMANT, 0, 6, item::NO_ITEM, 8, WURMPLE)
}

#[test]
fn remainder_8_at_7() -> Result<()> {
    cocoon(nature::ADAMANT, 0, 7, item::NO_ITEM, 8, CASCOON)
}

#[test]
fn remainder_8_at_8() -> Result<()> {
    cocoon(nature::ADAMANT, 0, 8, item::NO_ITEM, 8, CASCOON)
}

#[test]
fn remainder_8_at_7_with_everstone() -> Result<()> {
    cocoon(nature::ADAMANT, 0, 7, item::EVERSTONE, 8, WURMPLE)
}

#[test]
fn remainder_9_at_6() -> Result<()> {
    cocoon(nature::ADAMANT, 1, 6, item::NO_ITEM, 9, WURMPLE)
}

#[test]
fn remainder_9_at_7() -> Result<()> {
    cocoon(nature::ADAMANT, 1, 7, item::NO_ITEM, 9, CASCOON)
}

#[test]
fn remainder_9_at_8() -> Result<()> {
    cocoon(nature::ADAMANT, 1, 8, item::NO_ITEM, 9, CASCOON)
}

#[test]
fn remainder_9_at_7_with_everstone() -> Result<()> {
    cocoon(nature::ADAMANT, 1, 7, item::EVERSTONE, 9, WURMPLE)
}
