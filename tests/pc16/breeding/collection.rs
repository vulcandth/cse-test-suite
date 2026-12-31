//! Trigger ID reuse while an Egg is pending and again after delivery.
use super::*;
use crate::pc16::{Move as MoveTable, Pokemon, Table, collect};

fn pressure(b: &mut Emulator, table: Table, full: bool) -> Result<()> {
    // Use indexes outside the game data only to occupy conversion entries.
    let n = if full {
        table.capacity() - table.used(b)?
    } else {
        table.recent() + 1
    };
    table.allocate(b, 0x600, n)?;
    if full {
        assert_eq!(table.used(b)?, table.capacity());
        let id = table.id(b, 0x800)?;
        assert_eq!(table.entry(b, id)?, 0x800);
    } else {
        collect(b)?;
    }
    Ok(())
}

fn retained(reverse: bool, table: Table, full: bool, early: bool) -> Result<()> {
    let moves = [MIRROR_COAT, HAZE, MIST, FORESIGHT];
    let mut b = start(reverse, mother(WARTORTLE, moves), father(WARTORTLE, moves))?;
    if early {
        pressure(&mut b, table, full)?;
    }
    assert_eq!(receive(&mut b)?, SQUIRTLE);
    if !early {
        pressure(&mut b, table, full)?;
    }
    assert_eq!(b.species_at("wPartyMon2Species")?, SQUIRTLE);
    assert_eq!(attacks(&b)?, moves);
    for owner in ["wBreedMon1", "wBreedMon2"] {
        assert_eq!(b.species_at(&format!("{owner}Species"))?, WARTORTLE);
        let ids = b.read::<4>(&format!("{owner}Moves"))?;
        for (id, movement) in ids.into_iter().zip(moves) {
            assert_eq!(b.move_from_id(id)?, movement);
        }
    }
    Ok(())
}

orders!(
    collect_species_before_delivery,
    retained(Pokemon, false, true)
);
orders!(
    collect_species_after_delivery,
    retained(Pokemon, false, false)
);
orders!(fill_species_before_delivery, retained(Pokemon, true, true));
orders!(fill_species_after_delivery, retained(Pokemon, true, false));
orders!(
    collect_moves_before_delivery,
    retained(MoveTable, false, true)
);
orders!(
    collect_moves_after_delivery,
    retained(MoveTable, false, false)
);
orders!(fill_moves_before_delivery, retained(MoveTable, true, true));
orders!(fill_moves_after_delivery, retained(MoveTable, true, false));
