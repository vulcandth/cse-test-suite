//! A trade saves each local ID with both copies of the matching table.
use crate::{
    link::console,
    pc16::{Table, item_index},
    support::{prelude::*, sides::both_sides},
};
use cse_test_suite::CableClub;

fn reload(side: Side, backup: bool, evolves: bool, pressure: bool) -> Result<()> {
    let offered = if evolves {
        mon(ONIX, [ROCK_THROW, BIND, SCREECH, EARTHQUAKE]).item(item::METAL_COAT)
    } else if crate::GEN == 3 {
        mon(BLAZIKEN, [UPROAR, STOCKPILE, SWALLOW, HEAT_WAVE]).item(item::GOLD_BERRY)
    } else {
        mon(LUGIA, [AEROBLAST, PSYCHIC_M, HYDRO_PUMP, RECOVER]).item(item::GOLD_BERRY)
    };
    let mut a = console(
        side,
        [mon(EEVEE, [TACKLE]).item(item::BERRY), mon(RAICHU, [GROWL])],
    )?;
    let b = console(side.other(), offered.ot_id(0xfe12))?;
    if pressure {
        for t in [Table::Pokemon, Table::Move, Table::Item] {
            let free = t.capacity() - t.used(&a)?;
            t.allocate(&mut a, 0x1500, free)?;
            assert_eq!(t.used(&a)?, t.capacity());
        }
    }
    let mut trade = if side == Player {
        CableClub::new(a, b)?
    } else {
        CableClub::new(b, a)?
    }
    .trade_center()?;
    let r = if side == Player {
        trade.trade(2, 1)?
    } else {
        trade.trade(1, 2)?
    };
    assert!(r.completed);
    let reserve = trade.party(side, Player, 1)?;
    let received = trade.party(side, Player, 2)?;
    assert_eq!(reserve.species, EEVEE);
    let species = if evolves {
        STEELIX
    } else if crate::GEN == 3 {
        BLAZIKEN
    } else {
        LUGIA
    };
    assert_eq!(received.species, species);
    assert_eq!(
        received.item,
        if evolves {
            item::NO_ITEM
        } else {
            item::GOLD_BERRY
        }
    );
    trade.finish()?;
    let mut consoles = trade.into_consoles();
    let b = &mut consoles[side as usize];
    b.set("wPartyCount", 0)?;
    b.write("wPartyMon2Species", &[0; 6])?;
    b.put_word("wPartyMon2ID", 0)?;
    for t in [Table::Pokemon, Table::Item, Table::Move] {
        let n = if t == Table::Move { 512 } else { 256 };
        b.write(&t.label(""), &vec![0; n])?;
    }
    let which = if backup { "Backup" } else { "" };
    b.call(&format!("Load{which}PokemonData"))?;
    b.call(&format!("Load{which}IndexTables"))?;
    assert_eq!(b.byte("wPartyCount")?, 2);
    assert_eq!(b.word("wPartyMon2ID")?, 0xfe12);
    assert_eq!(b.party_member(Player, 1)?, reserve);
    assert_eq!(b.party_member(Player, 2)?, received);
    // Cross-check the same IDs with the public reader routines.
    let id = b.byte("wPartyMon2Species")?;
    assert_eq!(Table::Pokemon.index(b, id)?, species.id());
    let held = b.byte("wPartyMon2Item")?;
    if evolves {
        assert_eq!(held, 0);
    } else {
        assert_eq!(Table::Item.index(b, held)?, item_index(item::GOLD_BERRY));
    }
    let ids = b.read::<4>("wPartyMon2Moves")?;
    for (id, m) in ids.into_iter().zip(received.moves) {
        assert_eq!(Table::Move.index(b, id)?, m.id());
    }
    Ok(())
}
both_sides!(
    a_traded_party_reload_uses_the_primary_indexes,
    reload(false, false, false)
);
both_sides!(
    a_traded_party_reload_uses_the_backup_indexes,
    reload(true, false, false)
);
both_sides!(
    primary_indexes_after_collection_at_reception,
    reload(false, false, true)
);
both_sides!(
    backup_indexes_after_collection_at_reception,
    reload(true, false, true)
);
both_sides!(
    the_primary_uses_the_evolved_species_and_consumed_item,
    reload(false, true, false)
);
both_sides!(
    the_backup_uses_the_evolved_species_and_consumed_item,
    reload(true, true, false)
);
both_sides!(
    evolution_and_collection_before_the_primary_save,
    reload(false, true, true)
);
both_sides!(
    evolution_and_collection_before_the_backup_save,
    reload(true, true, true)
);
