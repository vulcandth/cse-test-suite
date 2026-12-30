use super::*;

// All writes go to the cartridge RAM of a fresh emulator. Start with
// nonmatching bytes to catch a no-op in either half of a round trip.
#[derive(Clone, Copy)]
enum Save {
    Primary,
    Backup,
}
use Save::{Backup, Primary};
impl Save {
    fn prefix(self) -> &'static str {
        match self {
            Primary => "",
            Backup => "Backup",
        }
    }
    fn data(self, table: Table) -> String {
        format!("s{}{:?}IndexTable", self.prefix(), table)
    }
    fn write(self, b: &mut Emulator) -> Result<()> {
        b.call(&format!("Save{}IndexTables", self.prefix()))?;
        assert_eq!(b.byte("hSRAMBank")?, 0xff);
        Ok(())
    }
    fn read(self, b: &mut Emulator) -> Result<()> {
        b.call(&format!("Load{}IndexTables", self.prefix()))?;
        assert_eq!(b.byte("hSRAMBank")?, 0xff);
        Ok(())
    }
}

fn party(b: &mut Emulator) -> Result<()> {
    b.set("wPartyCount", 1)?;
    let mon = Pokemon.id(b, 151)?;
    let held = Item.id(b, 0x0203)?;
    let attack = Move.id(b, 33)?;
    b.write("wPartySpecies", &[mon, 255])?;
    b.set("wPartyMon1Species", mon)?;
    b.set("wPartyMon1Item", held)?;
    b.write("wPartyMon1Moves", &[attack, 0, 0, 0])?;
    Ok(())
}

fn snapshot(b: &Emulator, table: Table, name: &str) -> Result<Vec<u8>> {
    if table == Move {
        Ok(b.read::<512>(name)?.to_vec())
    } else {
        Ok(b.read::<256>(name)?.to_vec())
    }
}

fn destination(copy: Save, table: Table) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    let name = copy.data(table);
    b.write(&name, &vec![0xa5; if table == Move { 512 } else { 256 }])?;
    copy.write(&mut b)?;
    let expected = snapshot(&b, table, &table.label(""))?;
    let actual = snapshot(&b, table, &name)?;
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual, expected);
    Ok(())
}

fn source(copy: Save, table: Table) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    let name = table.label("");
    let expected = snapshot(&b, table, &name)?;
    // Seed the independently named save field. Two wrong bank choices
    // during saving and loading can otherwise hide each other.
    b.write("sHallOfFame", &[0; 3150])?;
    b.write(&copy.data(table), &expected)?;
    b.write(&name, &vec![0; expected.len()])?;
    copy.read(&mut b)?;
    let actual = snapshot(&b, table, &name)?;
    assert_eq!(actual[0], expected[0]);
    assert_eq!(actual, expected);
    Ok(())
}

fn archive(copy: Save, record: &str) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    // One stored Hall of Fame team is 105 bytes on these revisions.
    b.write(record, &[0xa5; 105])?;
    copy.write(&mut b)?;
    let after = b.read::<105>(record)?;
    let changed = after.iter().filter(|&&v| v != 0xa5).count();
    assert_eq!(changed, 0);
    Ok(())
}

fn independent(copy: Save) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    b.write("sHallOfFame", &[0; 3150])?;
    copy.write(&mut b)?;
    let id = b.byte("wPartyMon1Item")?;
    assert_eq!(Item.entry(&b, id)?, 0x0203);
    b.write("sHallOfFame", &[0; 3150])?;
    copy.read(&mut b)?;
    assert_eq!(Item.entry(&b, id)?, 0x0203);
    Ok(())
}

fn roundtrip(copy: Save) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    for table in [Pokemon, Move, Item] {
        table.allocate(&mut b, 0x0600, table.recent() + 1)?;
    }
    b.call(&format!("Save{}PokemonData", copy.prefix()))?;
    copy.write(&mut b)?;
    for table in [Pokemon, Move, Item] {
        b.write(
            &table.label(""),
            &vec![0; if table == Move { 512 } else { 256 }],
        )?;
    }
    b.write("wPartyMon1Species", &[0; 6])?;
    b.call(&format!("Load{}PokemonData", copy.prefix()))?;
    copy.read(&mut b)?;
    for (table, name, index) in [
        (Pokemon, "wPartyMon1Species", 151),
        (Move, "wPartyMon1Moves", 33),
        (Item, "wPartyMon1Item", 0x0203),
    ] {
        let id = b.byte(name)?;
        assert_ne!(id, 0);
        assert_eq!(table.index(&mut b, id)?, index);
        assert_eq!(table.id(&mut b, index)?, id);
    }
    Ok(())
}
#[test]
fn primary_writes_species_table() -> Result<()> {
    destination(Primary, Pokemon)
}

#[test]
fn primary_loads_species_table() -> Result<()> {
    source(Primary, Pokemon)
}

#[test]
fn primary_writes_moves_table() -> Result<()> {
    destination(Primary, Move)
}

#[test]
fn primary_loads_moves_table() -> Result<()> {
    source(Primary, Move)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_writes_items_table() -> Result<()> {
    destination(Primary, Item)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_loads_items_table() -> Result<()> {
    source(Primary, Item)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_preserves_hall_of_fame_team_1() -> Result<()> {
    archive(Primary, "sHallOfFame1")
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_preserves_hall_of_fame_team_2() -> Result<()> {
    archive(Primary, "sHallOfFame2")
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_preserves_hall_of_fame_team_3() -> Result<()> {
    archive(Primary, "sHallOfFame3")
}

core_only! {
    #[test]
    #[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
    fn primary_preserves_hall_of_fame_team_4() -> Result<()> {
        archive(Primary, "sHallOfFame4")
    }
}
gen3_only! {
    #[test]
    fn primary_preserves_hall_of_fame_team_4() -> Result<()> {
        archive(Primary, "sHallOfFame4")
    }
}

#[test]
fn primary_preserves_hall_of_fame_team_5() -> Result<()> {
    archive(Primary, "sHallOfFame5")
}

#[test]
fn primary_preserves_hall_of_fame_team_30() -> Result<()> {
    archive(Primary, "sHallOfFame30")
}

#[test]
fn primary_party_round_trip() -> Result<()> {
    roundtrip(Primary)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn primary_item_survives_a_cleared_hall_of_fame() -> Result<()> {
    independent(Primary)
}

#[test]
fn backup_writes_species_table() -> Result<()> {
    destination(Backup, Pokemon)
}

#[test]
fn backup_loads_species_table() -> Result<()> {
    source(Backup, Pokemon)
}

#[test]
fn backup_writes_moves_table() -> Result<()> {
    destination(Backup, Move)
}

#[test]
fn backup_loads_moves_table() -> Result<()> {
    source(Backup, Move)
}

#[test]
fn backup_writes_items_table() -> Result<()> {
    destination(Backup, Item)
}

#[test]
fn backup_loads_items_table() -> Result<()> {
    source(Backup, Item)
}

#[test]
fn backup_preserves_hall_of_fame_team_1() -> Result<()> {
    archive(Backup, "sHallOfFame1")
}

#[test]
fn backup_preserves_hall_of_fame_team_2() -> Result<()> {
    archive(Backup, "sHallOfFame2")
}

#[test]
fn backup_preserves_hall_of_fame_team_3() -> Result<()> {
    archive(Backup, "sHallOfFame3")
}

#[test]
fn backup_preserves_hall_of_fame_team_4() -> Result<()> {
    archive(Backup, "sHallOfFame4")
}

#[test]
fn backup_preserves_hall_of_fame_team_5() -> Result<()> {
    archive(Backup, "sHallOfFame5")
}

#[test]
fn backup_preserves_hall_of_fame_team_30() -> Result<()> {
    archive(Backup, "sHallOfFame30")
}

#[test]
fn backup_party_round_trip() -> Result<()> {
    roundtrip(Backup)
}

#[test]
fn backup_item_survives_a_cleared_hall_of_fame() -> Result<()> {
    independent(Backup)
}

// Supply complete, independently placed tables so the bank used by the
// primary writer cannot mask whether the game's save check covers an item.
fn validation(copy: Save, change: Option<Table>) -> Result<()> {
    let mut b = machine()?;
    party(&mut b)?;
    for table in [Pokemon, Move, Item] {
        let source = snapshot(&b, table, &table.label(""))?;
        b.write(&copy.data(table), &source)?;
    }
    b.call(&format!("Save{}Checksum", copy.prefix()))?;
    if let Some(table) = change {
        let label = copy.data(table);
        assert_eq!(b.byte(&label)?, 1);
        b.set(&label, 0)?;
    }
    let valid = b.call(&format!("Verify{}Checksum", copy.prefix()))?.f & 0x80 != 0;
    assert_eq!(valid, change.is_none());
    Ok(())
}
#[test]
fn primary_accepts_intact_tables() -> Result<()> {
    validation(Primary, None)
}

#[test]
fn primary_detects_changed_species_count() -> Result<()> {
    validation(Primary, Some(Pokemon))
}

#[test]
fn primary_detects_changed_moves_count() -> Result<()> {
    validation(Primary, Some(Move))
}

#[test]
#[ignore = "The save check omits item IDs. See docs/regressions.md."]
fn primary_detects_changed_items_count() -> Result<()> {
    validation(Primary, Some(Item))
}

#[test]
fn backup_accepts_intact_tables() -> Result<()> {
    validation(Backup, None)
}

#[test]
fn backup_detects_changed_species_count() -> Result<()> {
    validation(Backup, Some(Pokemon))
}

#[test]
fn backup_detects_changed_moves_count() -> Result<()> {
    validation(Backup, Some(Move))
}

#[test]
#[ignore = "The save check omits item IDs. See docs/regressions.md."]
fn backup_detects_changed_items_count() -> Result<()> {
    validation(Backup, Some(Item))
}
