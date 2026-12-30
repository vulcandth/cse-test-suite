use super::*;

fn register(b: &mut Emulator, count: u8, species: u16) -> Result<()> {
    let id = Pokemon.id(b, species)?;
    b.set("wPartyCount", 1)?;
    b.write("wPartySpecies", &[id, 255])?;
    b.set("wPartyMon1Species", id)?;
    b.set("wPartyMon1Level", 50)?;
    b.set("wHallOfFameCount", count)?;
    b.call("GetHallOfFameParty")?;
    let [lo, hi] = species.to_le_bytes();
    assert_eq!(b.read::<3>("wHallOfFamePokemonList")?, [count, lo, hi]);
    b.call("AddHallOfFameEntry")?;
    Ok(())
}
fn history(save: Option<&str>, slot: u8) -> Result<()> {
    let mut b = machine()?;
    register(&mut b, 1, 151)?;
    register(&mut b, 2, 25)?;
    if let Some(label) = save {
        b.call(label)?;
    }
    b.set("wJumptableIndex", slot)?;
    let empty = b.call("LoadHOFTeam")?.f & 0x10 != 0;
    assert_eq!(empty, slot == 2);
    if !empty {
        let record = b.read::<3>("wHallOfFameTemp")?;
        assert_eq!(record, if slot == 0 { [2, 25, 0] } else { [1, 151, 0] });
    }
    Ok(())
}
fn record(slot: u8) -> Result<()> {
    let mut b = machine()?;
    b.write("sHallOfFame", &[0; 3150])?;
    register(&mut b, 1, 151)?;
    register(&mut b, 2, 25)?;
    b.set("wJumptableIndex", slot)?;
    let empty = b.call("LoadHOFTeam")?.f & 0x10 != 0;
    assert!(empty);
    Ok(())
}
#[test]
fn an_empty_team_is_absent() -> Result<()> {
    record(2)
}
#[test]
fn a_team_past_the_last_is_absent() -> Result<()> {
    record(30)
}
gen3_only! {
    #[test]
    fn blaziken_is_stored_as_a_full_species_index() -> Result<()> {
        let mut b = machine()?;
        register(&mut b, 1, 257)?;
        b.set("wJumptableIndex", 0)?;
        b.call("LoadHOFTeam")?;
        assert_eq!(b.read::<3>("wHallOfFameTemp")?, [1, 1, 1]);
        Ok(())
    }
}
#[test]
fn latest_team_before_saving() -> Result<()> {
    history(None, 0)
}

#[test]
fn previous_team_before_saving() -> Result<()> {
    history(None, 1)
}

#[test]
fn latest_team_after_saving() -> Result<()> {
    history(Some("SaveGameData"), 0)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn previous_team_after_saving() -> Result<()> {
    history(Some("SaveGameData"), 1)
}

#[test]
fn latest_team_after_a_link_save() -> Result<()> {
    history(Some("SaveAfterLinkTrade"), 0)
}

#[test]
#[ignore = "The primary item table uses the Hall of Fame bank. See docs/regressions.md."]
fn previous_team_after_a_link_save() -> Result<()> {
    history(Some("SaveAfterLinkTrade"), 1)
}

#[test]
fn latest_team_after_the_backup() -> Result<()> {
    history(Some("SaveBackupIndexTables"), 0)
}

#[test]
fn previous_team_after_the_backup() -> Result<()> {
    history(Some("SaveBackupIndexTables"), 1)
}
