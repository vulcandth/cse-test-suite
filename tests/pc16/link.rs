//! Fill a receiving table before the handshake. Mid-transfer collection
//! must preserve the local team and every ID already assigned to the visitor.
use crate::{
    link::console,
    pc16::{Table, item_index},
    support::{prelude::*, sides::both_sides},
};
use cse_test_suite::{CableClub, LinkRoom};

fn visitors() -> [Mon; 6] {
    [
        mon(PIKACHU, [THUNDERSHOCK, GROWL, QUICK_ATTACK, THUNDER]).item(item::LIGHT_BALL),
        mon(GENGAR, [SHADOW_BALL, HYPNOSIS, DREAM_EATER, LICK]).item(item::LEFTOVERS),
        mon(SNORLAX, [REST, SNORE, BODY_SLAM, AMNESIA]).item(item::MINT_BERRY),
        mon(ONIX, [EARTHQUAKE, ROCK_SLIDE, SCREECH, BIND]).item(item::METAL_COAT),
        mon(LUGIA, [AEROBLAST, PSYCHIC_M, HYDRO_PUMP, RECOVER]).item(item::MYSTIC_WATER),
        mon(PARAS, [SCRATCH, STUN_SPORE, LEECH_LIFE, SPORE]).item(item::TINYMUSHROOM),
    ]
}

fn receive(side: Side, t: Table, free: u8) -> Result<()> {
    let mut host = console(side, mon(EEVEE, [TACKLE]).item(item::BERRY))?;
    let guest = console(side.other(), visitors())?;
    // Keep the marker clear of the low IDs still present in the
    // received party during conversion, and out of the recent ring.
    t.allocate(&mut host, 0x1000, 40)?;
    let marker = t.id(&mut host, 0x1100)?;
    let fill = t.capacity() - t.used(&host)? - free;
    t.allocate(&mut host, 0x1200, fill)?;
    assert_eq!(t.capacity() - t.used(&host)?, free);
    let mut c = if side == Player {
        CableClub::new(host, guest)?
    } else {
        CableClub::new(guest, host)?
    };
    let local = c.party(side, Player, 1)?;
    let team = (1..=6)
        .map(|slot| c.party(side.other(), Player, slot))
        .collect::<Result<Vec<_>>>()?;
    let room = LinkRoom::Colosseum;
    assert_eq!(c.enter(room, room)?, [true; 2]);
    assert_eq!(t.capacity() - t.used(c.emulator(side))?, free);
    c.exchange_parties()?;
    let b = c.emulator(side);
    let required = if t == Table::Move { 24 } else { 6 };
    assert_eq!(t.entry(b, marker)? == 0x1100, free >= required);
    assert_eq!(t.used(b)? == t.capacity(), free == required);
    assert_eq!(c.party(side, Player, 1)?, local);
    assert_eq!(c.party(side.other(), Opponent, 1)?, local);
    for (n, expected) in team.into_iter().enumerate() {
        let slot = n as u8 + 1;
        assert_eq!(c.party(side, Opponent, slot)?, expected);
        let prefix = format!("wOTPartyMon{slot}");
        let id = b.byte(&format!("{prefix}Species"))?;
        assert_eq!(Table::Pokemon.entry(b, id)?, expected.species.id());
        assert_eq!(b.read::<6>("wOTPartySpecies")?[n], id);
        let held = b.byte(&format!("{prefix}Item"))?;
        assert_eq!(Table::Item.entry(b, held)?, item_index(expected.item));
        for (id, movement) in b
            .read::<4>(&format!("{prefix}Moves"))?
            .into_iter()
            .zip(expected.moves)
        {
            assert_eq!(Table::Move.entry(b, id)?, movement.id());
        }
    }
    Ok(())
}
both_sides!(no_free_species_slots, receive(Table::Pokemon, 0));
both_sides!(three_free_species_slots, receive(Table::Pokemon, 3));
both_sides!(six_free_species_slots, receive(Table::Pokemon, 6));
both_sides!(no_free_item_slots, receive(Table::Item, 0));
both_sides!(three_free_item_slots, receive(Table::Item, 3));
both_sides!(six_free_item_slots, receive(Table::Item, 6));
both_sides!(no_free_move_slots, receive(Table::Move, 0));
both_sides!(thirteen_free_move_slots, receive(Table::Move, 13));
both_sides!(twenty_four_free_move_slots, receive(Table::Move, 24));
