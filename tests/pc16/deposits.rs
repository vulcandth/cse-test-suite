//! Deposit a real held item, then request one more entry than the table holds.
//! A party copy changes only whether another reference protects this ID.
use super::*;

fn pressure(b: &mut Emulator, extra: bool) -> Result<()> {
    // Leftovers is above index 100 on both branches.
    Item.allocate(b, 1, 99)?;
    assert_eq!(Item.used(b)?, 100);
    if extra {
        Item.id(b, 100)?;
    }
    Ok(())
}

fn daycare(lady: bool, full: bool, protected: bool) -> Result<()> {
    let mut b = machine()?;
    let item = item_index(item::LEFTOVERS);
    let id = Item.id(&mut b, item)?;
    let first = Pokemon.id(&mut b, species::EEVEE.id())?;
    let second = Pokemon.id(&mut b, species::PIKACHU.id())?;
    let tackle = Move.id(&mut b, moves::TACKLE.id())?;
    b.set("wPartyCount", 2)?;
    b.write("wPartySpecies", &[first, second, 255])?;
    b.set("wPartyMon1Species", first)?;
    b.set("wPartyMon1Moves", tackle)?;
    b.set("wPartyMon1PP", 35)?;
    b.write("wPartyMon1Exp", &[0x01, 0xe8, 0x48])?;
    b.set("wPartyMon1Level", 50)?;
    b.set("wPartyMon1Item", id)?;
    b.set("wPartyMon2Species", second)?;
    b.set("wPartyMon2Level", 50)?;
    b.put_word("wPartyMon1HP", 100)?;
    b.put_word("wPartyMon2HP", 100)?;
    if protected {
        b.set("wPartyMon2Item", id)?;
    }
    b.call(if lady {
        "DepositMonWithDayCareLady"
    } else {
        "DepositMonWithDayCareMan"
    })?;
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.byte("wPartyMon1Species")?, second);
    assert_eq!(
        b.byte(if lady {
            "wBreedMon2Item"
        } else {
            "wBreedMon1Item"
        })?,
        id
    );
    pressure(&mut b, full)?;
    b.set("wPokemonWithdrawDepositParameter", u8::from(lady))?;
    b.set("wCurPartyLevel", 50)?;
    b.set("wPrevPartyLevel", 50)?;
    b.call("RetrieveBreedmon")?;
    assert_eq!(b.byte("wPartyCount")?, 2);
    assert_eq!(b.byte("wPartyMon2Species")?, first);
    assert_eq!(b.byte("wPartyMon2Moves")?, tackle);
    let result = b.byte("wPartyMon2Item")?;
    assert_eq!(Item.entry(&b, result)?, item);
    Ok(())
}
fn buffer(full: bool, protected: bool) -> Result<()> {
    let mut b = machine()?;
    let item = item_index(item::LEFTOVERS);
    let id = Item.id(&mut b, item)?;
    let species = Pokemon.id(&mut b, species::EEVEE.id())?;
    b.set("wBufferMonSpecies", species)?;
    b.set("wBufferMonAltSpecies", species)?;
    b.set("wBufferMonItem", id)?;
    b.set("wBufferMonLevel", 50)?;
    if protected {
        b.set("wPartyMon1Item", id)?;
    }
    pressure(&mut b, full)?;
    b.call("EncodeBufferMon")?;
    let result = u16::from_le_bytes([
        b.byte("wEncodedBufferMonItemLow")?,
        b.byte("wEncodedBufferMonItemHigh")?,
    ]);
    assert_eq!(result, item);
    Ok(())
}
#[test]
fn day_care_man_at_capacity() -> Result<()> {
    daycare(false, false, false)
}

#[test]
#[ignore = "Item collection misses Day Care items. See docs/regressions.md."]
fn day_care_man_when_full() -> Result<()> {
    daycare(false, true, false)
}

#[test]
fn day_care_man_with_party_copy() -> Result<()> {
    daycare(false, true, true)
}

#[test]
fn day_care_lady_at_capacity() -> Result<()> {
    daycare(true, false, false)
}

#[test]
#[ignore = "Item collection misses Day Care items. See docs/regressions.md."]
fn day_care_lady_when_full() -> Result<()> {
    daycare(true, true, false)
}

#[test]
fn day_care_lady_with_party_copy() -> Result<()> {
    daycare(true, true, true)
}

#[test]
fn pc_buffer_at_capacity() -> Result<()> {
    buffer(false, false)
}

#[test]
#[ignore = "Item collection misses the PC buffer. See docs/regressions.md."]
fn pc_buffer_when_full() -> Result<()> {
    buffer(true, false)
}

#[test]
fn pc_buffer_with_party_copy() -> Result<()> {
    buffer(true, true)
}
