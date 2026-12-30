use super::*;
use std::collections::HashSet;

fn reserved(table: Table, id: u8, index: u16) -> Result<()> {
    let mut b = machine()?;
    let first = table.id(&mut b, 0x2001)?;
    let head = b.byte(&table.label("LastAllocatedIndex"))?;
    let cache = b.read::<16>(&table.label("EntryCache"))?;
    assert_eq!(table.id(&mut b, index)?, id);
    assert_eq!(table.index(&mut b, id)?, index);
    assert_eq!(table.used(&b)?, 1);
    assert_eq!(table.index(&mut b, first)?, 0x2001);
    assert_eq!(b.byte(&table.label("LastAllocatedIndex"))?, head);
    assert_eq!(b.read::<16>(&table.label("EntryCache"))?, cache);
    Ok(())
}

fn roundtrip(table: Table, index: u16) -> Result<()> {
    let mut b = machine()?;
    let id = table.id(&mut b, index)?;
    assert!((1..=table.capacity()).contains(&id));
    assert_eq!(table.used(&b)?, 1);
    assert_eq!(table.entry(&b, id)?, index);
    assert_eq!(table.index(&mut b, id)?, index);
    let head = b.byte(&table.label("LastAllocatedIndex"))?;
    assert_eq!(table.id(&mut b, index)?, id);
    assert_eq!(b.byte(&table.label("LastAllocatedIndex"))?, head);
    assert_eq!(table.used(&b)?, 1);
    Ok(())
}

fn distinct(table: Table, first: u16, second: u16) -> Result<()> {
    let mut b = machine()?;
    let x = table.id(&mut b, first)?;
    let y = table.id(&mut b, second)?;
    assert_ne!(x, y);
    assert_eq!(table.index(&mut b, x)?, first);
    assert_eq!(table.index(&mut b, y)?, second);
    for _ in 0..3 {
        assert_eq!(table.id(&mut b, first)?, x);
        assert_eq!(table.id(&mut b, second)?, y);
    }
    assert_eq!(table.used(&b)?, 2);
    Ok(())
}

fn fill(table: Table) -> Result<()> {
    let mut b = machine()?;
    let ids = table.allocate(&mut b, 0x401, table.capacity())?;
    let unique: HashSet<_> = ids.iter().copied().collect();
    assert_eq!(unique, (1..=table.capacity()).collect());
    for (pos, id) in ids.iter().enumerate().rev() {
        let index = 0x401 + pos as u16;
        assert_eq!(table.index(&mut b, *id)?, index);
        assert_eq!(table.id(&mut b, index)?, *id);
        assert_eq!(table.entry(&b, *id)?, index);
    }
    assert_eq!(table.used(&b)?, table.capacity());
    Ok(())
}

fn ring(table: Table) -> Result<()> {
    let mut b = machine()?;
    let recent = table.recent();
    let ids = table.allocate(&mut b, 0x100, 2 * recent + 1)?;
    let label = table.label("LastAllocated");
    let head = usize::from(b.byte(&table.label("LastAllocatedIndex"))?);
    let tail = &ids[ids.len() - usize::from(recent)..];
    let ring = if recent == 8 {
        b.read::<8>(&label)?.to_vec()
    } else {
        b.read::<16>(&label)?.to_vec()
    };
    assert!(head < ring.len());
    for (n, id) in tail.iter().rev().enumerate() {
        assert_eq!(ring[(head + ring.len() - n) % ring.len()], *id);
    }
    Ok(())
}

fn collision(table: Table) -> Result<()> {
    let mut b = machine()?;
    // Both words hash to 3. Switching between them exercises the slow search.
    let cache = table.label("EntryCache");
    let a = table.id(&mut b, 0x0201)?;
    let b_id = table.id(&mut b, 0x0102)?;
    assert_eq!(b.read::<16>(&cache)?[3], b_id);
    assert_ne!(a, b_id);
    assert_eq!(table.id(&mut b, 0x0201)?, a);
    assert_eq!(b.read::<16>(&cache)?[3], a);
    assert_eq!(table.id(&mut b, 0x0102)?, b_id);
    assert_eq!(table.used(&b)?, 2);
    Ok(())
}

fn registers(table: Table) -> Result<()> {
    let mut b = machine()?;
    let start = b.byte("hROMBank")?;
    let write = format!("Get{table:?}IDFromIndex");
    let read = format!("Get{table:?}IndexFromID");
    for (name, inputs) in [
        (&write, [(BC, 0x1234), (DE, 0x89ab), (HL, 0x0210)]),
        (&read, [(BC, 0x1234), (DE, 0x89ab), (AF, 0x0100)]),
    ] {
        let c = b.call_with(name, &inputs)?;
        assert_eq!([c.b, c.c, c.d, c.e], [0x12, 0x34, 0x89, 0xab]);
        assert_eq!(b.byte("hROMBank")?, start);
        if name == &read {
            assert_eq!([c.h, c.l], [2, 16]);
        } else {
            assert_eq!(c.a, 1);
        }
    }
    Ok(())
}

fn lock_slots(table: Table) -> Result<()> {
    let mut b = machine()?;
    let ids = table.allocate(&mut b, 0x200, table.locks())?;
    for (slot, &id) in ids.iter().enumerate() {
        assert_eq!(table.locked(&mut b, slot as u8)?, 0);
        table.lock(&mut b, slot as u8, id)?;
    }
    for (slot, &id) in ids.iter().enumerate().rev() {
        assert_eq!(table.locked(&mut b, slot as u8)?, id);
        table.lock(&mut b, slot as u8, 0)?;
        assert_eq!(table.locked(&mut b, slot as u8)?, 0);
        assert_eq!(table.index(&mut b, id)?, 0x200 + slot as u16);
    }
    Ok(())
}

fn independent(table: Table) -> Result<()> {
    let mut b = machine()?;
    let tables = [Pokemon, Move, Item];
    let indices = [0x12, 0x0112, 0x0312];
    for (t, v) in tables.into_iter().zip(indices) {
        let id = t.id(&mut b, v)?;
        assert_eq!(id, 1);
        t.lock(&mut b, 0, id)?;
    }
    table.lock(&mut b, 0, 0)?;
    let _ = table.id(&mut b, 0x400)?;
    for (t, v) in tables.into_iter().zip(indices) {
        assert_eq!(t.locked(&mut b, 0)?, u8::from(t != table));
        assert_eq!(t.index(&mut b, 1)?, v);
        assert_eq!(t.used(&b)?, if t == table { 2 } else { 1 });
    }
    Ok(())
}

macro_rules! conversions {
    ($name:ident,$table:ident,$last:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zero_needs_no_allocation() -> Result<()> {
                reserved($table, 0, 0)
            }
            #[test]
            fn sentinel_needs_no_allocation() -> Result<()> {
                reserved($table, 255, 0xffff)
            }
            #[test]
            fn value_below_reserved_range() -> Result<()> {
                roundtrip($table, $last)
            }
            #[test]
            fn ff_with_a_zero_high_byte_is_ordinary() -> Result<()> {
                roundtrip($table, 0xff)
            }
            #[test]
            fn zero_low_byte_is_ordinary() -> Result<()> {
                roundtrip($table, 0x100)
            }
            #[test]
            fn high_bit_is_retained() -> Result<()> {
                roundtrip($table, 0x8042)
            }
            #[test]
            fn same_low_byte() -> Result<()> {
                distinct($table, 0x0001, 0x0101)
            }
            #[test]
            fn same_high_byte() -> Result<()> {
                distinct($table, 0x0101, 0x0102)
            }
            #[test]
            fn swapped_bytes() -> Result<()> {
                distinct($table, 0x0403, 0x0304)
            }
            #[test]
            fn cache_collision() -> Result<()> {
                collision($table)
            }
            #[test]
            fn every_slot_and_a_lookup_while_full() -> Result<()> {
                fill($table)
            }
            #[test]
            fn recent_allocations_wrap_twice() -> Result<()> {
                ring($table)
            }
            #[test]
            fn every_lock_can_be_set_read_and_cleared() -> Result<()> {
                lock_slots($table)
            }
            #[test]
            fn registers_and_rom_bank_preserved() -> Result<()> {
                registers($table)
            }
            #[test]
            fn matching_ids_do_not_cross_tables() -> Result<()> {
                independent($table)
            }
        }
    };
}
conversions!(species, Pokemon, 0xfffc);
conversions!(moves, Move, 0xfffe);
conversions!(items, Item, 0xfffe);

#[test]
fn species_fd_is_reserved() -> Result<()> {
    reserved(Pokemon, 0xfd, 0xfffd)
}
#[test]
fn species_fe_is_reserved() -> Result<()> {
    reserved(Pokemon, 0xfe, 0xfffe)
}
#[test]
fn move_fd_is_ordinary() -> Result<()> {
    roundtrip(Move, 0xfffd)
}
#[test]
fn item_fd_is_ordinary() -> Result<()> {
    roundtrip(Item, 0xfffd)
}
