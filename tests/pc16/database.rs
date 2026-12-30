//! Database addresses are one-based. A separate bank bit accompanies
//! every pointer, including slots 8/9 and 16/17 in the same box.
use super::{storage::*, *};

fn read_slot(b: &mut Emulator, cell: u16, record: Record) -> Result<()> {
    let cpu = b.call_with("GetStorageBoxMon", &[(BC, cell)])?;
    assert_eq!(cpu.f & (CARRY | ZERO), 0);
    assert_eq!(b.byte("hSRAMBank")?, 0xff);
    assert_eq!(b.read::<2>("wBufferMonBox")?, cell.to_be_bytes());
    record.check_indexes(b)?;
    record.check_pp(b)?;
    assert_eq!(b.byte("wBufferMonHappiness")?, record.happiness);
    Ok(())
}

fn pointer(box_number: u8, slot: u8, bank: u8, entry: u8) -> Result<()> {
    let mut b = empty_boxes()?;
    let cell = pair(box_number, slot);
    let record = Record::default();
    stored(&mut b, record, bank, entry, cell)?;
    let metadata = b.read::<23>(&format!("sNewBox{box_number}"))?;
    let mut expected = [0; 23];
    let pos = usize::from(slot - 1);
    expected[pos] = entry;
    expected[20 + pos / 8] = (bank - 1) << (pos % 8);
    assert_eq!(metadata, expected);
    let cpu = b.call_with("GetStorageBoxPointer", &[(BC, cell)])?;
    assert_eq!((cpu.d, cpu.e), (bank, entry));
    let name = format!("sNewBoxMons{bank}Mon{entry}");
    assert_eq!(
        b.byte(&format!("{name}SpeciesLow"))?,
        record.species.id() as u8
    );
    assert_eq!(b.byte(&format!("{name}Happiness"))?, record.happiness);
    b.call("FlushStorageSystem")?;
    read_slot(&mut b, cell, record)
}

fn across_banks(first: u8, last: u8, entry: u8) -> Result<()> {
    let mut b = empty_boxes()?;
    let one = Record::default();
    let two = Record {
        species: species::PIKACHU,
        item: item::POKE_BALL,
        ups: [3, 2, 1, 0],
        happiness: 70,
        ..one
    };
    stored(&mut b, one, 1, entry, pair(1, first))?;
    stored(&mut b, two, 2, entry, pair(1, last))?;
    b.call("FlushStorageSystem")?;
    read_slot(&mut b, pair(1, first), one)?;
    read_slot(&mut b, pair(1, last), two)?;
    assert_eq!(swap(&mut b, pair(1, first), pair(1, last))?, 0);
    read_slot(&mut b, pair(1, first), two)?;
    read_slot(&mut b, pair(1, last), one)?;
    Ok(())
}

// Start a second emulator with only the saved record and its pointer.
// Deliberately allocate unrelated IDs first so a stale runtime ID cannot
// accidentally refer to the right species, move or item.
fn reload(record: Record, bank: u8, entry: u8, prefill: bool) -> Result<()> {
    let cell = pair(15, 20);
    let mut source = empty_boxes()?;
    stored(&mut source, record, bank, entry, cell)?;
    let name = format!("sNewBoxMons{bank}Mon{entry}");
    let mut b = empty_boxes()?;
    if prefill {
        for table in [Pokemon, Move, Item] {
            table.allocate(&mut b, 5, 7)?;
        }
    }
    b.write("sNewBox15", &source.read::<33>("sNewBox15")?)?;
    if GEN == 2 {
        b.write(&name, &source.read::<51>(&name)?)?;
    } else {
        b.write(&name, &source.read::<52>(&name)?)?;
    }
    b.call("FlushStorageSystem")?;
    read_slot(&mut b, cell, record)?;
    if prefill {
        assert!(b.byte("wBufferMonSpecies")? > 7);
        assert!(b.byte("wBufferMonItem")? > 7);
        assert!(b.byte("wBufferMonMoves")? > 7);
    }
    Ok(())
}

fn live(bank: u8, entry: u8, backup: bool, remove: bool) -> Result<()> {
    let mut b = empty_boxes()?;
    let cell = pair(1, 1);
    let pointer = pair(bank, entry);
    stored(&mut b, Record::default(), bank, entry, cell)?;
    if backup {
        b.write("sBackupNewBox1", &b.read::<33>("sNewBox1")?)?;
    }
    if remove {
        b.call_with("RemoveStorageBoxMon", &[(BC, cell)])?;
    }
    b.call("FlushStorageSystem")?;
    let cpu = b.call_with("IsStorageUsed", &[(DE, pointer)])?;
    assert_eq!(cpu.f & ZERO == 0, backup || !remove);
    let slot = b.call_with("GetStorageBoxMon", &[(BC, cell)])?;
    assert_eq!(slot.f & ZERO != 0, remove);
    if remove {
        assert_eq!(b.byte("wBufferMonSlot")?, 0);
    }
    if backup {
        b.write("sBackupNewBox1", &[0; 33])?;
        b.call("FlushStorageSystem")?;
        assert_eq!(
            b.call_with("IsStorageUsed", &[(DE, pointer)])?.f & ZERO == 0,
            !remove
        );
    }
    Ok(())
}
#[test]
fn bank_1_box_1_slot_1() -> Result<()> {
    pointer(1, 1, 1, 1)
}

#[test]
fn bank_1_box_15_slot_1() -> Result<()> {
    pointer(15, 1, 1, 1)
}

#[test]
fn bank_1_box_1_slot_8() -> Result<()> {
    pointer(1, 8, 1, 8)
}

#[test]
fn bank_1_box_15_slot_8() -> Result<()> {
    pointer(15, 8, 1, 8)
}

#[test]
fn bank_1_box_1_slot_9() -> Result<()> {
    pointer(1, 9, 1, 9)
}

#[test]
fn bank_1_box_15_slot_9() -> Result<()> {
    pointer(15, 9, 1, 9)
}

#[test]
fn bank_1_box_1_slot_16() -> Result<()> {
    pointer(1, 16, 1, 16)
}

#[test]
fn bank_1_box_15_slot_16() -> Result<()> {
    pointer(15, 16, 1, 16)
}

#[test]
fn bank_1_box_1_slot_17() -> Result<()> {
    pointer(1, 17, 1, 17)
}

#[test]
fn bank_1_box_15_slot_17() -> Result<()> {
    pointer(15, 17, 1, 17)
}

#[test]
fn bank_1_box_1_slot_20() -> Result<()> {
    pointer(1, 20, 1, LAST)
}

#[test]
fn bank_1_box_15_slot_20() -> Result<()> {
    pointer(15, 20, 1, LAST)
}

#[test]
fn bank_1_saved_only_entry_1() -> Result<()> {
    live(1, 1, true, true)
}

#[test]
fn bank_1_removed_entry_1() -> Result<()> {
    live(1, 1, false, true)
}

#[test]
fn bank_1_both_copies_entry_1() -> Result<()> {
    live(1, 1, true, false)
}

#[test]
fn bank_1_current_only_entry_1() -> Result<()> {
    live(1, 1, false, false)
}

#[test]
fn reload_bank_1_entry_1_new_ids() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        1,
        1,
        true,
    )
}

#[test]
fn reload_bank_1_entry_1_empty_tables() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        1,
        1,
        false,
    )
}

#[test]
fn bank_1_saved_only_entry_last() -> Result<()> {
    live(1, LAST, true, true)
}

#[test]
fn bank_1_removed_entry_last() -> Result<()> {
    live(1, LAST, false, true)
}

#[test]
fn bank_1_both_copies_entry_last() -> Result<()> {
    live(1, LAST, true, false)
}

#[test]
fn bank_1_current_only_entry_last() -> Result<()> {
    live(1, LAST, false, false)
}

#[test]
fn reload_bank_1_entry_last_new_ids() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        1,
        LAST,
        true,
    )
}

#[test]
fn reload_bank_1_entry_last_empty_tables() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        1,
        LAST,
        false,
    )
}

#[test]
fn bank_2_box_1_slot_1() -> Result<()> {
    pointer(1, 1, 2, 1)
}

#[test]
fn bank_2_box_15_slot_1() -> Result<()> {
    pointer(15, 1, 2, 1)
}

#[test]
fn bank_2_box_1_slot_8() -> Result<()> {
    pointer(1, 8, 2, 8)
}

#[test]
fn bank_2_box_15_slot_8() -> Result<()> {
    pointer(15, 8, 2, 8)
}

#[test]
fn bank_2_box_1_slot_9() -> Result<()> {
    pointer(1, 9, 2, 9)
}

#[test]
fn bank_2_box_15_slot_9() -> Result<()> {
    pointer(15, 9, 2, 9)
}

#[test]
fn bank_2_box_1_slot_16() -> Result<()> {
    pointer(1, 16, 2, 16)
}

#[test]
fn bank_2_box_15_slot_16() -> Result<()> {
    pointer(15, 16, 2, 16)
}

#[test]
fn bank_2_box_1_slot_17() -> Result<()> {
    pointer(1, 17, 2, 17)
}

#[test]
fn bank_2_box_15_slot_17() -> Result<()> {
    pointer(15, 17, 2, 17)
}

#[test]
fn bank_2_box_1_slot_20() -> Result<()> {
    pointer(1, 20, 2, LAST)
}

#[test]
fn bank_2_box_15_slot_20() -> Result<()> {
    pointer(15, 20, 2, LAST)
}

#[test]
fn bank_2_saved_only_entry_1() -> Result<()> {
    live(2, 1, true, true)
}

#[test]
fn bank_2_removed_entry_1() -> Result<()> {
    live(2, 1, false, true)
}

#[test]
fn bank_2_both_copies_entry_1() -> Result<()> {
    live(2, 1, true, false)
}

#[test]
fn bank_2_current_only_entry_1() -> Result<()> {
    live(2, 1, false, false)
}

#[test]
fn reload_bank_2_entry_1_new_ids() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        2,
        1,
        true,
    )
}

#[test]
fn reload_bank_2_entry_1_empty_tables() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        2,
        1,
        false,
    )
}

#[test]
fn bank_2_saved_only_entry_last() -> Result<()> {
    live(2, LAST, true, true)
}

#[test]
fn bank_2_removed_entry_last() -> Result<()> {
    live(2, LAST, false, true)
}

#[test]
fn bank_2_both_copies_entry_last() -> Result<()> {
    live(2, LAST, true, false)
}

#[test]
fn bank_2_current_only_entry_last() -> Result<()> {
    live(2, LAST, false, false)
}

#[test]
fn reload_bank_2_entry_last_new_ids() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        2,
        LAST,
        true,
    )
}

#[test]
fn reload_bank_2_entry_last_empty_tables() -> Result<()> {
    reload(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        2,
        LAST,
        false,
    )
}

#[test]
fn swap_banks_in_slots_1_and_20_at_entry_1() -> Result<()> {
    across_banks(1, 20, 1)
}

#[test]
fn swap_banks_in_slots_1_and_20_at_entry_last() -> Result<()> {
    across_banks(1, 20, LAST)
}

#[test]
fn swap_banks_in_slots_8_and_9_at_entry_1() -> Result<()> {
    across_banks(8, 9, 1)
}

#[test]
fn swap_banks_in_slots_8_and_9_at_entry_last() -> Result<()> {
    across_banks(8, 9, LAST)
}

#[test]
fn swap_banks_in_slots_16_and_17_at_entry_1() -> Result<()> {
    across_banks(16, 17, 1)
}

#[test]
fn swap_banks_in_slots_16_and_17_at_entry_last() -> Result<()> {
    across_banks(16, 17, LAST)
}

gen3_only! {
    #[test]
    fn reload_extensions_bank_1_entry_1_new_ids() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            1,
            1,
            true,
        )
    }

    #[test]
    fn reload_extensions_bank_1_entry_1_empty_tables() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            1,
            1,
            false,
        )
    }

    #[test]
    fn reload_extensions_bank_1_entry_last_new_ids() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            1,
            LAST,
            true,
        )
    }

    #[test]
    fn reload_extensions_bank_1_entry_last_empty_tables() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            1,
            LAST,
            false,
        )
    }

    #[test]
    fn reload_extensions_bank_2_entry_1_new_ids() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            2,
            1,
            true,
        )
    }

    #[test]
    fn reload_extensions_bank_2_entry_1_empty_tables() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            2,
            1,
            false,
        )
    }

    #[test]
    fn reload_extensions_bank_2_entry_last_new_ids() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            2,
            LAST,
            true,
        )
    }

    #[test]
    fn reload_extensions_bank_2_entry_last_empty_tables() -> Result<()> {
        reload(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::POUND,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            2,
            LAST,
            false,
        )
    }
}
