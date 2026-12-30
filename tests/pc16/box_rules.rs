use super::{storage::*, withdrawal::party, *};

const BOX: u16 = 0x0101;

fn holding(held: cse_test_suite::Item, refused: bool) -> Result<()> {
    let mut b = empty_boxes()?;
    party(
        &mut b,
        Record {
            item: held,
            ..Record::default()
        },
    )?;
    let id = b.byte("wPartyMon2Item")?;
    let count = b.byte("wPartyCount")?;
    assert_eq!(swap(&mut b, 2, BOX)?, if refused { 5 } else { 0 });
    if refused {
        assert_eq!(b.byte("wPartyCount")?, count);
        assert_eq!(b.byte("wPartyMon2Item")?, id);
        assert_eq!(b.byte("sNewBox1Entries")?, 0);
    } else {
        assert_eq!(b.byte("wPartyCount")?, count - 1);
        assert_eq!(swap(&mut b, BOX, 0)?, 0);
        let restored = b.byte("wPartyMon2Item")?;
        assert_eq!(Item.index(&mut b, restored)?, item_index(held));
    }
    Ok(())
}

fn health(hp: u16, slot: Option<Record>) -> Result<()> {
    let mut b = empty_boxes()?;
    party(&mut b, Record::default())?;
    b.put_word("wPartyMon1HP", hp)?;
    if let Some(record) = slot {
        stored(&mut b, record, 2, LAST, BOX)?;
    }
    let original = b.byte("wPartyMon2Species")?;
    let blocked = hp == 0 && slot.is_none_or(|m| m.egg);
    assert_eq!(swap(&mut b, 2, BOX)?, if blocked { 4 } else { 0 });
    assert_eq!(b.word("wPartyMon1HP")?, hp);
    if blocked {
        assert_eq!(b.byte("wPartyCount")?, 2);
        assert_eq!(b.byte("wPartyMon2Species")?, original);
        assert_eq!(
            b.byte("sNewBox1Entries")?,
            if slot.is_none() { 0 } else { LAST }
        );
    } else if let Some(incoming) = slot {
        let mon = b.byte("wPartyMon2Species")?;
        assert_eq!(Pokemon.index(&mut b, mon)?, incoming.species.id());
        assert_eq!(b.word("wPartyMon2HP")? == 0, incoming.egg);
    } else {
        assert_eq!(b.byte("wPartyCount")?, 1);
    }
    Ok(())
}

fn fill_box(b: &mut Emulator, number: u8) -> Result<()> {
    let mut entries = [0; 20];
    for (i, ptr) in entries.iter_mut().enumerate() {
        *ptr = (number - 1) % 7 * 20 + i as u8 + 1;
    }
    b.write(&format!("sNewBox{number}Entries"), &entries)?;
    if number > 7 {
        b.write(&format!("sNewBox{number}Banks"), &[255, 255, 15])?;
    }
    Ok(())
}

fn space(active: u8, free: Option<(u8, u8)>) -> Result<()> {
    let mut b = empty_boxes()?;
    b.set("wCurBox", active - 1)?;
    for n in 1..=15 {
        let mut pointers = [0; 23];
        for j in 1..=20 {
            let i = usize::from(j - 1);
            if free == Some((n, j)) {
                continue;
            }
            let offset = u16::from(n - 1) * 20 + u16::from(j);
            if offset > u16::from(LAST) {
                pointers[i] = (offset - u16::from(LAST)) as u8;
                pointers[20 + i / 8] |= 1 << (i % 8);
            } else {
                pointers[i] = offset as u8;
            }
        }
        b.write(&format!("sNewBox{n}Entries"), &pointers)?;
    }
    b.call("FlushStorageSystem")?;
    let cpu = b.call("NewStorageBoxPointer")?;
    assert_eq!(cpu.f & CARRY != 0, free.is_none());
    if let Some((box_number, slot)) = free {
        assert_eq!(cpu.f & ZERO != 0, active == box_number);
        assert_eq!((cpu.b, cpu.c), (box_number, slot));
        let expected = u16::from(box_number - 1) * 20 + u16::from(slot);
        let bank = 1 + u8::from(expected > u16::from(LAST));
        assert_eq!(
            (cpu.d, cpu.e),
            (bank, ((expected - 1) % u16::from(LAST)) as u8 + 1)
        );
    } else {
        assert_ne!(cpu.f & ZERO, 0);
    }
    assert_eq!(b.byte("wCurBox")?, active - 1);
    Ok(())
}

fn next_box(active: u8, full: bool) -> Result<()> {
    let mut b = empty_boxes()?;
    b.set("wCurBox", active - 1)?;
    if full {
        fill_box(&mut b, active)?;
    }
    b.call("FlushStorageSystem")?;
    let cpu = b.call("NewStorageBoxPointer")?;
    assert_eq!(cpu.f & CARRY, 0);
    assert_eq!(cpu.f & ZERO == 0, full);
    assert_eq!(
        (cpu.b, cpu.c),
        (if full { active % 15 + 1 } else { active }, 1)
    );
    Ok(())
}
#[test]
fn stores_no_item() -> Result<()> {
    holding(item::NO_ITEM, false)
}

#[test]
fn stores_berry() -> Result<()> {
    holding(item::BERRY, false)
}

#[test]
fn stores_leftovers() -> Result<()> {
    holding(item::LEFTOVERS, false)
}

#[test]
fn stores_poke_ball() -> Result<()> {
    holding(item::POKE_BALL, false)
}

#[test]
fn blocks_flower_mail() -> Result<()> {
    holding(item::FLOWER_MAIL, true)
}

#[test]
fn blocks_surf_mail() -> Result<()> {
    holding(item::SURF_MAIL, true)
}

#[test]
fn blocks_litebluemail() -> Result<()> {
    holding(item::LITEBLUEMAIL, true)
}

#[test]
fn blocks_eon_mail() -> Result<()> {
    holding(item::EON_MAIL, true)
}

#[test]
fn blocks_morph_mail() -> Result<()> {
    holding(item::MORPH_MAIL, true)
}

#[test]
fn blocks_bluesky_mail() -> Result<()> {
    holding(item::BLUESKY_MAIL, true)
}

#[test]
fn empty_box_slot_with_0_hp_on_the_bench() -> Result<()> {
    health(0, None)
}

#[test]
fn empty_box_slot_with_1_hp_on_the_bench() -> Result<()> {
    health(1, None)
}

#[test]
fn egg_box_slot_with_0_hp_on_the_bench() -> Result<()> {
    health(
        0,
        Some(Record {
            species: species::PICHU,
            egg: true,
            ..Record::default()
        }),
    )
}

#[test]
fn egg_box_slot_with_1_hp_on_the_bench() -> Result<()> {
    health(
        1,
        Some(Record {
            species: species::PICHU,
            egg: true,
            ..Record::default()
        }),
    )
}

#[test]
fn healthy_box_slot_with_0_hp_on_the_bench() -> Result<()> {
    health(
        0,
        Some(Record {
            species: species::PIKACHU,
            ..Record::default()
        }),
    )
}

#[test]
fn healthy_box_slot_with_1_hp_on_the_bench() -> Result<()> {
    health(
        1,
        Some(Record {
            species: species::PIKACHU,
            ..Record::default()
        }),
    )
}

#[test]
fn from_box_1_only_box_1_slot_1_is_free() -> Result<()> {
    space(1, Some((1, 1)))
}

#[test]
fn from_box_1_only_box_8_slot_17_is_free() -> Result<()> {
    space(1, Some((8, 17)))
}

#[test]
fn from_box_1_only_box_15_slot_20_is_free() -> Result<()> {
    space(1, Some((15, 20)))
}

#[test]
fn no_space_starting_in_box_1() -> Result<()> {
    space(1, None)
}

#[test]
fn full_box_1() -> Result<()> {
    next_box(1, true)
}

#[test]
fn empty_box_1() -> Result<()> {
    next_box(1, false)
}

#[test]
fn from_box_8_only_box_1_slot_1_is_free() -> Result<()> {
    space(8, Some((1, 1)))
}

#[test]
fn from_box_8_only_box_8_slot_17_is_free() -> Result<()> {
    space(8, Some((8, 17)))
}

#[test]
fn from_box_8_only_box_15_slot_20_is_free() -> Result<()> {
    space(8, Some((15, 20)))
}

#[test]
fn no_space_starting_in_box_8() -> Result<()> {
    space(8, None)
}

#[test]
fn full_box_8() -> Result<()> {
    next_box(8, true)
}

#[test]
fn empty_box_8() -> Result<()> {
    next_box(8, false)
}

#[test]
fn from_box_15_only_box_1_slot_1_is_free() -> Result<()> {
    space(15, Some((1, 1)))
}

#[test]
fn from_box_15_only_box_8_slot_17_is_free() -> Result<()> {
    space(15, Some((8, 17)))
}

#[test]
fn from_box_15_only_box_15_slot_20_is_free() -> Result<()> {
    space(15, Some((15, 20)))
}

#[test]
fn no_space_starting_in_box_15() -> Result<()> {
    space(15, None)
}

#[test]
fn full_box_15() -> Result<()> {
    next_box(15, true)
}

#[test]
fn empty_box_15() -> Result<()> {
    next_box(15, false)
}
