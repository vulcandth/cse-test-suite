use super::*;

fn start(level: u8) -> Result<Emulator> {
    let mut b = machine()?;
    b.set("wBTChoiceOfLvlGroup", level / 10)?;
    b.call("ResetBattleTowerTrainersSRAM")?;
    Ok(b)
}
// The first six mutually compatible choices across two trainers in each room.
fn teams(level: u8) -> [u8; 6] {
    match level {
        20 => [0, 1, 2, 3, 4, 6],
        30 => [0, 2, 3, 4, 6, 7],
        100 => [0, 1, 2, 4, 5, 6],
        _ => [0, 1, 2, 3, 4, 5],
    }
}
fn opponent(level: u8) -> Result<Emulator> {
    let mut b = start(level)?;
    let [a, c, d, ..] = teams(level);
    assert_eq!(b.tower_draws(&[0, a, c, d])?, 4);
    for n in 1..=3 {
        assert_eq!(b.byte(&format!("wBT_OTMon{n}Level"))?, level);
    }
    Ok(b)
}
fn lineup(b: &Emulator, table: Table) -> Result<Vec<u8>> {
    let mut ids = vec![];
    for n in 1..=3 {
        let name = format!("wBT_OTMon{n}");
        match table {
            Pokemon => ids.push(b.byte(&format!("{name}Species"))?),
            Item => ids.push(b.byte(&format!("{name}Item"))?),
            Move => ids.extend_from_slice(&b.read::<4>(&format!("{name}Moves"))?),
        }
    }
    assert!(!ids.contains(&0), "{ids:?}");
    Ok(ids)
}
fn locks(table: Table, slot: u8, first: u8) -> Result<()> {
    let mut b = opponent(10)?;
    let ids = lineup(&b, table)?;
    let id = ids[usize::from(slot)];
    assert_ne!(table.entry(&b, id)?, 0);
    assert_eq!(table.locked(&mut b, first + slot)?, id);
    Ok(())
}
fn team_after_collection(table: Table, age: bool, party: bool) -> Result<()> {
    let mut b = opponent(10)?;
    let ids = lineup(&b, table)?;
    let expected = ids
        .iter()
        .map(|&id| table.entry(&b, id))
        .collect::<Result<Vec<_>>>()?;
    if party {
        let width = if table == Move { 4 } else { 1 };
        let field = if table == Move { "Moves" } else { "Item" };
        for (i, chunk) in ids.chunks_exact(width).enumerate() {
            b.write(&format!("wPartyMon{}{field}", i + 1), chunk)?;
        }
    }
    if age {
        table.allocate(&mut b, 0x600, table.recent())?;
    }
    collect(&mut b)?;
    for (id, index) in ids.into_iter().zip(expected) {
        assert_ne!(index, 0);
        assert_eq!(table.entry(&b, id)?, index);
    }
    Ok(())
}
fn history(level: u8) -> Result<()> {
    let mut b = opponent(level)?;
    let mons = lineup(&b, Pokemon)?;
    let stored = b.read::<6>("sBTMonPrevTrainer1")?;
    for (i, id) in mons.iter().enumerate() {
        assert!(!mons[..i].contains(id));
        assert_eq!(
            Pokemon.index(&mut b, *id)?.to_le_bytes(),
            stored[2 * i..2 * i + 2]
        );
    }
    b.set("sNrOfBeatenBattleTowerTrainers", 1)?;
    let [first, _, last, x, y, z] = teams(level);
    assert_eq!(b.tower_draws(&[0, 1, first, x, last, y, z])?, 7);
    assert_eq!(b.read::<6>("sBTMonPrevPrevTrainer1")?, stored);
    for id in lineup(&b, Pokemon)? {
        assert!(!mons.contains(&id));
    }
    Ok(())
}
#[test]
fn lock_species_1() -> Result<()> {
    locks(Pokemon, 0, 11)
}

#[test]
fn lock_species_2() -> Result<()> {
    locks(Pokemon, 1, 11)
}

#[test]
fn lock_species_3() -> Result<()> {
    locks(Pokemon, 2, 11)
}

#[test]
fn retain_species_immediately() -> Result<()> {
    team_after_collection(Pokemon, false, false)
}

#[test]
fn retain_species_after_aging() -> Result<()> {
    team_after_collection(Pokemon, true, false)
}

#[test]
fn lock_moves_1_slot_1() -> Result<()> {
    locks(Move, 0, 0)
}

#[test]
fn lock_moves_1_slot_2() -> Result<()> {
    locks(Move, 1, 0)
}

#[test]
fn lock_moves_1_slot_3() -> Result<()> {
    locks(Move, 2, 0)
}

#[test]
fn lock_moves_1_slot_4() -> Result<()> {
    locks(Move, 3, 0)
}

#[test]
fn lock_moves_2_slot_1() -> Result<()> {
    locks(Move, 4, 0)
}

#[test]
fn lock_moves_2_slot_2() -> Result<()> {
    locks(Move, 5, 0)
}

#[test]
fn lock_moves_2_slot_3() -> Result<()> {
    locks(Move, 6, 0)
}

#[test]
fn lock_moves_2_slot_4() -> Result<()> {
    locks(Move, 7, 0)
}

#[test]
fn lock_moves_3_slot_1() -> Result<()> {
    locks(Move, 8, 0)
}

#[test]
fn lock_moves_3_slot_2() -> Result<()> {
    locks(Move, 9, 0)
}

#[test]
fn lock_moves_3_slot_3() -> Result<()> {
    locks(Move, 10, 0)
}

#[test]
fn lock_moves_3_slot_4() -> Result<()> {
    locks(Move, 11, 0)
}

#[test]
#[ignore = "Move collection drops the Tower team's locked moves. See docs/regressions.md."]
fn retain_moves_immediately() -> Result<()> {
    team_after_collection(Move, false, false)
}

#[test]
#[ignore = "Move collection drops the Tower team's locked moves. See docs/regressions.md."]
fn retain_moves_after_aging() -> Result<()> {
    team_after_collection(Move, true, false)
}

#[test]
#[ignore = "The Tower reuses the first item lock for all three members. See docs/regressions.md."]
fn lock_items_1() -> Result<()> {
    locks(Item, 0, 8)
}

#[test]
#[ignore = "The Tower reuses the first item lock for all three members. See docs/regressions.md."]
fn lock_items_2() -> Result<()> {
    locks(Item, 1, 8)
}

#[test]
#[ignore = "The Tower reuses the first item lock for all three members. See docs/regressions.md."]
fn lock_items_3() -> Result<()> {
    locks(Item, 2, 8)
}

#[test]
fn retain_items_immediately() -> Result<()> {
    team_after_collection(Item, false, false)
}

#[test]
#[ignore = "The Tower reuses the first item lock for all three members. See docs/regressions.md."]
fn retain_items_after_aging() -> Result<()> {
    team_after_collection(Item, true, false)
}

#[test]
fn history_level_10() -> Result<()> {
    history(10)
}

#[test]
fn history_level_20() -> Result<()> {
    history(20)
}

#[test]
fn history_level_30() -> Result<()> {
    history(30)
}

#[test]
fn history_level_40() -> Result<()> {
    history(40)
}

#[test]
fn history_level_50() -> Result<()> {
    history(50)
}

#[test]
fn history_level_60() -> Result<()> {
    history(60)
}

#[test]
fn history_level_70() -> Result<()> {
    history(70)
}

#[test]
fn history_level_80() -> Result<()> {
    history(80)
}

#[test]
fn history_level_90() -> Result<()> {
    history(90)
}

#[test]
fn history_level_100() -> Result<()> {
    history(100)
}

#[test]
fn retain_items_with_party_copy() -> Result<()> {
    team_after_collection(Item, true, true)
}

#[test]
fn retain_moves_with_party_copy() -> Result<()> {
    team_after_collection(Move, true, true)
}

// The first two are Jolteon (MiracleBerry) and Espeon (Leftovers).
// Wobbuffet (Focus Band) is always the next legal alternative.
fn choice(candidate: u8, accept: bool, expected: cse_test_suite::Species) -> Result<()> {
    let mut b = start(10)?;
    let draws = b.tower_draws(&[0, 0, 1, candidate, 3])?;
    assert_eq!(b.species_at("wBT_OTMon1Species")?, species::JOLTEON);
    assert_eq!(b.species_at("wBT_OTMon2Species")?, species::ESPEON);
    assert_eq!(b.species_at("wBT_OTMon3Species")?, expected);
    assert_eq!(draws, if accept { 4 } else { 5 });
    Ok(())
}
#[test]
fn accept_umbreon() -> Result<()> {
    choice(2, true, species::UMBREON)
}

#[test]
fn reject_jolteon_again() -> Result<()> {
    choice(0, false, species::WOBBUFFET)
}

#[test]
#[ignore = "The Tower misses duplicate species in the second slot. See docs/regressions.md."]
fn reject_espeon_again() -> Result<()> {
    choice(1, false, species::WOBBUFFET)
}

#[test]
#[ignore = "The Tower compares temporary held IDs with raw item indexes. See docs/regressions.md."]
fn reject_kangaskhan_with_miracleberry() -> Result<()> {
    choice(4, false, species::WOBBUFFET)
}

#[test]
#[ignore = "The Tower compares temporary held IDs with raw item indexes. See docs/regressions.md."]
fn reject_aerodactyl_with_leftovers() -> Result<()> {
    choice(7, false, species::WOBBUFFET)
}

#[test]
#[ignore = "The Tower compares temporary held IDs with raw item indexes. See docs/regressions.md."]
fn accept_porygon2_with_brightpowder() -> Result<()> {
    choice(10, true, species::PORYGON2)
}
