//! Exercise the two LoadEnemyMon paths that consume an existing party.
//! No serial exchange is needed to check the received record's field offsets.
use crate::{PROFILE, support::sides::both_sides};
use cse_test_suite::{Emulator, Result, Side, species::EEVEE};

fn preserves_party(side: Side, tower: bool) -> Result<()> {
    let mut emu = Emulator::new(PROFILE, side)?;
    emu.set(
        if tower {
            "wInBattleTowerBattle"
        } else {
            "wLinkMode"
        },
        if tower { 1 } else { 3 },
    )?;
    emu.set("wBattleMode", 2)?;
    emu.species(side, EEVEE.id())?;
    let id = emu.byte(&side.mon("Species"))?;
    for party in ["wParty", "wOTParty"] {
        emu.set(&format!("{party}Count"), 1)?;
        emu.write(&format!("{party}Species"), &[id, 0xff])?;
        let mon = |field: &str| format!("{party}Mon1{field}");
        emu.set(&mon("Species"), id)?;
        emu.set(&mon("CaughtLocation"), 12)?;
        emu.set(&mon("Level"), 43)?;
        emu.set(&mon("Status"), 0)?;
        emu.put_word(&mon("HP"), 61)?;
        emu.put_word(&mon("MaxHP"), 120)?;
        emu.set(&mon("Happiness"), 70)?;
    }
    emu.call(if side == Side::Player {
        "InitBattleMon"
    } else {
        "LoadEnemyMon"
    })?;
    assert_eq!(emu.byte(&side.mon("Species"))?, id);
    assert_eq!(emu.byte(&side.mon("Happiness"))?, 70);
    let level = emu.byte(&side.mon("Level"))?;
    let status = emu.byte(&side.mon("Status"))?;
    let hp = emu.word(&side.mon("HP"))?;
    let max = emu.word(&side.mon("MaxHP"))?;
    assert_eq!((level, status, hp, max), (43, 0, 61, 120));
    Ok(())
}

core_only! {
    both_sides!(link_entry_keeps_level_status_and_hp, preserves_party(false));
    both_sides!(tower_entry_keeps_level_status_and_hp, preserves_party(true));
}
gen3_only! {
    both_sides!(
        link_entry_keeps_level_status_and_hp,
        preserves_party(false),
        ignore_opponent = "Gen3 InitEnemyMon reads the caught location as the level"
    );
    both_sides!(
        tower_entry_keeps_level_status_and_hp,
        preserves_party(true),
        ignore_opponent = "Gen3 InitEnemyMon reads the caught location as the level"
    );
}
