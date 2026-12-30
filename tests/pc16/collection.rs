use super::*;
const BASE: u16 = 0x1101;
const NEXT: u16 = 0x2201;

// Forced collection sweeps all tables. One extra allocation on a full
// table asks only its own collector for space. A freed slot may be reused.
fn sweep(b: &mut Emulator, table: Table, pressure: bool) -> Result<()> {
    if pressure {
        assert_eq!(table.used(b)?, table.capacity());
        let fresh = table.id(b, NEXT)?;
        assert_eq!(table.index(b, fresh)?, NEXT);
    } else {
        collect(b)?;
    }
    Ok(())
}

fn retained(table: Table, pressure: bool, age: u8, keep: bool) -> Result<()> {
    let mut b = machine()?;
    let n = if pressure {
        table.capacity()
    } else {
        table.recent() + 1
    };
    let ids = table.allocate(&mut b, BASE, n)?;
    let pos = n - 1 - age;
    let id = ids[usize::from(pos)];
    let before = BASE + u16::from(pos);
    assert_eq!(table.index(&mut b, id)?, before);
    sweep(&mut b, table, pressure)?;
    if keep {
        assert_eq!(table.entry(&b, id)?, before);
    } else {
        let after = table.entry(&b, id)?;
        assert!(after == 0 || after == NEXT);
    }
    Ok(())
}

fn protect(table: Table, pressure: bool, slot: u8, unlock: bool) -> Result<()> {
    let mut b = machine()?;
    let first = table.id(&mut b, BASE)?;
    table.lock(&mut b, slot, first)?;
    let more = if pressure {
        table.capacity() - 1
    } else {
        table.recent()
    };
    table.allocate(&mut b, BASE + 1, more)?;
    if unlock {
        table.lock(&mut b, slot, 0)?;
    }
    sweep(&mut b, table, pressure)?;
    assert_eq!(table.locked(&mut b, slot)?, if unlock { 0 } else { first });
    let value = table.entry(&b, first)?;
    if unlock {
        assert!(value == 0 || value == NEXT);
    } else {
        assert_eq!(value, BASE);
    }
    Ok(())
}

fn recount(table: Table, pressure: bool) -> Result<()> {
    let mut b = machine()?;
    table.allocate(&mut b, BASE, table.capacity())?;
    sweep(&mut b, table, pressure)?;
    let occupied = (1..=table.capacity())
        .filter(|&id| table.entry(&b, id).unwrap() != 0)
        .count();
    assert_eq!(table.used(&b)? as usize, occupied);
    assert_eq!(table.used(&b)?, table.recent() + u8::from(pressure));
    Ok(())
}

fn cache(table: Table) -> Result<()> {
    let mut b = machine()?;
    let id = table.id(&mut b, BASE)?;
    table.allocate(&mut b, BASE + 1, table.recent())?;
    assert_eq!(table.id(&mut b, BASE)?, id);
    collect(&mut b)?;
    // Finding the old value in the cache was not a fresh allocation.
    assert_eq!(table.entry(&b, id)?, 0);
    let used = table.used(&b)?;
    let new_id = table.id(&mut b, BASE)?;
    assert_eq!(table.index(&mut b, new_id)?, BASE);
    assert_eq!(table.used(&b)?, used + 1);
    Ok(())
}
fn separate(table: Table, other: Table) -> Result<()> {
    let mut b = machine()?;
    let id = table.id(&mut b, BASE)?;
    let other_id = other.id(&mut b, NEXT)?;
    assert_eq!(other_id, id);
    table.allocate(&mut b, BASE + 1, table.recent())?;
    let label = match other {
        Pokemon => "wPartyMon1Species",
        Move => "wPartyMon1Moves",
        Item => "wPartyMon1Item",
    };
    b.set(label, other_id)?;
    collect(&mut b)?;
    assert_eq!(other.entry(&b, other_id)?, NEXT);
    assert_eq!(table.entry(&b, id)?, 0);
    Ok(())
}

fn last_slot(table: Table, live: bool) -> Result<()> {
    let mut b = machine()?;
    let ids = table.allocate(&mut b, BASE, table.capacity())?;
    // Clear recent status by collecting once with a live party reference
    // and allocating a full ring of new entries.
    let id = ids[ids.len() - 1];
    assert_eq!(id, table.capacity());
    let label = match table {
        Pokemon => "wPartyMon6Species",
        Move => "wPartyMon6Moves",
        Item => "wPartyMon6Item",
    };
    b.set(label, id)?;
    collect(&mut b)?;
    let index = BASE + u16::from(table.capacity()) - 1;
    assert_eq!(table.entry(&b, id)?, index);
    table.allocate(&mut b, NEXT, table.recent())?;
    if !live {
        b.set(label, 0)?;
    }
    collect(&mut b)?;
    assert_eq!(table.entry(&b, id)?, if live { index } else { 0 });
    Ok(())
}
mod species {
    use super::*;
    #[test]
    fn forced_newest() -> Result<()> {
        retained(Pokemon, false, 0, true)
    }

    #[test]
    fn forced_oldest_recent() -> Result<()> {
        retained(Pokemon, false, Pokemon.recent() - 1, true)
    }

    #[test]
    fn forced_just_outside_ring() -> Result<()> {
        retained(Pokemon, false, Pokemon.recent(), false)
    }

    #[test]
    fn forced_first_lock() -> Result<()> {
        protect(Pokemon, false, 0, false)
    }

    #[test]
    fn forced_first_lock_cleared() -> Result<()> {
        protect(Pokemon, false, 0, true)
    }

    #[test]
    fn forced_last_lock() -> Result<()> {
        protect(Pokemon, false, Pokemon.locks() - 1, false)
    }

    #[test]
    fn forced_last_lock_cleared() -> Result<()> {
        protect(Pokemon, false, Pokemon.locks() - 1, true)
    }

    #[test]
    fn forced_recounts_occupied_slots() -> Result<()> {
        recount(Pokemon, false)
    }

    #[test]
    fn full_newest() -> Result<()> {
        retained(Pokemon, true, 0, true)
    }

    #[test]
    fn full_oldest_recent() -> Result<()> {
        retained(Pokemon, true, Pokemon.recent() - 1, true)
    }

    #[test]
    fn full_just_outside_ring() -> Result<()> {
        retained(Pokemon, true, Pokemon.recent(), false)
    }

    #[test]
    fn full_first_lock() -> Result<()> {
        protect(Pokemon, true, 0, false)
    }

    #[test]
    fn full_first_lock_cleared() -> Result<()> {
        protect(Pokemon, true, 0, true)
    }

    #[test]
    fn full_last_lock() -> Result<()> {
        protect(Pokemon, true, Pokemon.locks() - 1, false)
    }

    #[test]
    fn full_last_lock_cleared() -> Result<()> {
        protect(Pokemon, true, Pokemon.locks() - 1, true)
    }

    #[test]
    fn full_recounts_occupied_slots() -> Result<()> {
        recount(Pokemon, true)
    }

    #[test]
    fn cache_does_not_keep_a_dead_entry() -> Result<()> {
        cache(Pokemon)
    }

    #[test]
    fn same_id_in_moves_does_not_keep_an_entry() -> Result<()> {
        separate(Pokemon, Move)
    }

    #[test]
    fn same_id_in_items_does_not_keep_an_entry() -> Result<()> {
        separate(Pokemon, Item)
    }

    #[test]
    fn keep_the_last_slot_in_use() -> Result<()> {
        last_slot(Pokemon, true)
    }

    #[test]
    fn release_the_last_slot_once_unused() -> Result<()> {
        last_slot(Pokemon, false)
    }
}
mod moves {
    use super::*;
    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn forced_newest() -> Result<()> {
        retained(Move, false, 0, true)
    }

    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn forced_oldest_recent() -> Result<()> {
        retained(Move, false, Move.recent() - 1, true)
    }

    #[test]
    fn forced_just_outside_ring() -> Result<()> {
        retained(Move, false, Move.recent(), false)
    }

    #[test]
    #[ignore = "Move collection drops locked IDs. See docs/regressions.md."]
    fn forced_first_lock() -> Result<()> {
        protect(Move, false, 0, false)
    }

    #[test]
    fn forced_first_lock_cleared() -> Result<()> {
        protect(Move, false, 0, true)
    }

    #[test]
    #[ignore = "Move collection drops locked IDs. See docs/regressions.md."]
    fn forced_last_lock() -> Result<()> {
        protect(Move, false, Move.locks() - 1, false)
    }

    #[test]
    fn forced_last_lock_cleared() -> Result<()> {
        protect(Move, false, Move.locks() - 1, true)
    }

    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn forced_recounts_occupied_slots() -> Result<()> {
        recount(Move, false)
    }

    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn full_newest() -> Result<()> {
        retained(Move, true, 0, true)
    }

    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn full_oldest_recent() -> Result<()> {
        retained(Move, true, Move.recent() - 1, true)
    }

    #[test]
    fn full_just_outside_ring() -> Result<()> {
        retained(Move, true, Move.recent(), false)
    }

    #[test]
    #[ignore = "Move collection drops locked IDs. See docs/regressions.md."]
    fn full_first_lock() -> Result<()> {
        protect(Move, true, 0, false)
    }

    #[test]
    fn full_first_lock_cleared() -> Result<()> {
        protect(Move, true, 0, true)
    }

    #[test]
    #[ignore = "Move collection drops locked IDs. See docs/regressions.md."]
    fn full_last_lock() -> Result<()> {
        protect(Move, true, Move.locks() - 1, false)
    }

    #[test]
    fn full_last_lock_cleared() -> Result<()> {
        protect(Move, true, Move.locks() - 1, true)
    }

    #[test]
    #[ignore = "Move collection skips the recent-ID ring. See docs/regressions.md."]
    fn full_recounts_occupied_slots() -> Result<()> {
        recount(Move, true)
    }

    #[test]
    fn cache_does_not_keep_a_dead_entry() -> Result<()> {
        cache(Move)
    }

    #[test]
    #[ignore = "Move collection reuses stale marks. See docs/regressions.md."]
    fn same_id_in_species_does_not_keep_an_entry() -> Result<()> {
        separate(Move, Pokemon)
    }

    #[test]
    fn same_id_in_items_does_not_keep_an_entry() -> Result<()> {
        separate(Move, Item)
    }

    #[test]
    fn keep_the_last_slot_in_use() -> Result<()> {
        last_slot(Move, true)
    }

    #[test]
    #[ignore = "Move collection reuses stale marks. See docs/regressions.md."]
    fn release_the_last_slot_once_unused() -> Result<()> {
        last_slot(Move, false)
    }
}
mod items {
    use super::*;
    #[test]
    fn forced_newest() -> Result<()> {
        retained(Item, false, 0, true)
    }

    #[test]
    fn forced_oldest_recent() -> Result<()> {
        retained(Item, false, Item.recent() - 1, true)
    }

    #[test]
    fn forced_just_outside_ring() -> Result<()> {
        retained(Item, false, Item.recent(), false)
    }

    #[test]
    fn forced_first_lock() -> Result<()> {
        protect(Item, false, 0, false)
    }

    #[test]
    fn forced_first_lock_cleared() -> Result<()> {
        protect(Item, false, 0, true)
    }

    #[test]
    fn forced_last_lock() -> Result<()> {
        protect(Item, false, Item.locks() - 1, false)
    }

    #[test]
    fn forced_last_lock_cleared() -> Result<()> {
        protect(Item, false, Item.locks() - 1, true)
    }

    #[test]
    fn forced_recounts_occupied_slots() -> Result<()> {
        recount(Item, false)
    }

    #[test]
    fn full_newest() -> Result<()> {
        retained(Item, true, 0, true)
    }

    #[test]
    fn full_oldest_recent() -> Result<()> {
        retained(Item, true, Item.recent() - 1, true)
    }

    #[test]
    fn full_just_outside_ring() -> Result<()> {
        retained(Item, true, Item.recent(), false)
    }

    #[test]
    fn full_first_lock() -> Result<()> {
        protect(Item, true, 0, false)
    }

    #[test]
    fn full_first_lock_cleared() -> Result<()> {
        protect(Item, true, 0, true)
    }

    #[test]
    fn full_last_lock() -> Result<()> {
        protect(Item, true, Item.locks() - 1, false)
    }

    #[test]
    fn full_last_lock_cleared() -> Result<()> {
        protect(Item, true, Item.locks() - 1, true)
    }

    #[test]
    fn full_recounts_occupied_slots() -> Result<()> {
        recount(Item, true)
    }

    #[test]
    fn cache_does_not_keep_a_dead_entry() -> Result<()> {
        cache(Item)
    }

    #[test]
    fn same_id_in_species_does_not_keep_an_entry() -> Result<()> {
        separate(Item, Pokemon)
    }

    #[test]
    fn same_id_in_moves_does_not_keep_an_entry() -> Result<()> {
        separate(Item, Move)
    }

    #[test]
    fn keep_the_last_slot_in_use() -> Result<()> {
        last_slot(Item, true)
    }

    #[test]
    fn release_the_last_slot_once_unused() -> Result<()> {
        last_slot(Item, false)
    }
}

// Use only ordinary moves on both generations. The 231st distinct move
// requests the first collection without explicitly calling the collector.
fn tackle(locked: bool, party: bool) -> Result<()> {
    let mut b = machine()?;
    let id = Move.id(&mut b, cse_test_suite::moves::TACKLE.id())?;
    if locked {
        Move.lock(&mut b, 0, id)?;
    }
    if party {
        b.set("wPartyMon1Moves", id)?;
    }
    Move.allocate(&mut b, 1, 230)?;
    assert_eq!(Move.used(&b)?, 230);
    let next = Move.id(&mut b, cse_test_suite::moves::IRON_TAIL.id())?;
    assert_eq!(Move.entry(&b, next)?, cse_test_suite::moves::IRON_TAIL.id());
    if locked {
        assert_eq!(Move.locked(&mut b, 0)?, id);
        assert_eq!(Move.entry(&b, id)?, cse_test_suite::moves::TACKLE.id());
    } else {
        assert_ne!(Move.entry(&b, id)?, cse_test_suite::moves::TACKLE.id());
    }
    Ok(())
}
#[test]
#[ignore = "Move collection drops locked IDs. See docs/regressions.md."]
fn tackle_in_tower_lock() -> Result<()> {
    tackle(true, false)
}

#[test]
fn tackle_in_tower_lock_and_party() -> Result<()> {
    tackle(true, true)
}

#[test]
fn tackle_with_no_reference() -> Result<()> {
    tackle(false, false)
}
