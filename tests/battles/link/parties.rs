//! Compare permanent identities after two independent games allocate and
//! send their parties. The one-byte IDs need not agree between consoles.
use super::*;

fn received() -> Result<CableClub> {
    exchange(teams()?, Colosseum)
}

fn copy(side: Side, slot: u8, expected: Species) -> Result<()> {
    let c = received()?;
    let local = c.party(side, Player, slot)?;
    assert_eq!(local.species, expected);
    assert_eq!(c.party(side.other(), Opponent, slot)?, local);
    Ok(())
}

macro_rules! members {
    ($($name:ident: $side:ident, $slot:literal, $species:ident),+ $(,)?) => {$(
        #[test]
        fn $name() -> Result<()> { copy($side, $slot, $species) }
    )+};
}

members! {
    player_slot_1_contains_squirtle: Player, 1, SQUIRTLE,
    player_slot_2_contains_pikachu: Player, 2, PIKACHU,
    player_slot_3_contains_sandshrew: Player, 3, SANDSHREW,
    player_slot_4_contains_marill: Player, 4, MARILL,
    player_slot_5_contains_espeon: Player, 5, ESPEON,
    player_slot_6_contains_mew: Player, 6, MEW,
    opponent_slot_1_contains_bulbasaur: Opponent, 1, BULBASAUR,
    opponent_slot_2_contains_eevee: Opponent, 2, EEVEE,
    opponent_slot_3_contains_sandshrew: Opponent, 3, SANDSHREW,
    opponent_slot_4_contains_cubone: Opponent, 4, CUBONE,
    opponent_slot_5_contains_flareon: Opponent, 5, FLAREON,
    opponent_slot_6_contains_abra: Opponent, 6, ABRA,
}

fn identity(side: Side, id: u16) -> Result<()> {
    let c = received()?;
    assert_eq!(c.emulator(side).word("wPlayerID")?, id);
    assert_eq!(c.emulator(side.other()).word("wOTPlayerID")?, id);
    Ok(())
}
#[test]
fn one_reserved_byte_in_the_player_id_survives_the_transfer() -> Result<()> {
    identity(Player, 0xfe01)
}
#[test]
fn two_reserved_bytes_in_the_opponent_id_survive_the_transfer() -> Result<()> {
    identity(Opponent, 0xfefe)
}

#[test]
fn an_id_without_reserved_bytes_stays_intact() -> Result<()> {
    let mut a = console(Player, mon(MEW, MOVES))?;
    let mut b = console(Opponent, mon(MARILL, MOVES))?;
    a.put_word("wPlayerID", 0x1234)?;
    b.put_word("wPlayerID", 0x5678)?;
    let c = exchange(CableClub::new(a, b)?, Colosseum)?;
    assert_eq!(c.emulator(Player).word("wOTPlayerID")?, 0x5678);
    assert_eq!(c.emulator(Opponent).word("wOTPlayerID")?, 0x1234);
    Ok(())
}

fn reserved(side: Side, slot: u8) -> Result<()> {
    let c = received()?;
    let outgoing = c.emulator(side).word(&format!("wPartyMon{slot}ID"))?;
    assert!(outgoing.to_be_bytes().contains(&0xfe));
    assert_eq!(
        c.emulator(side.other())
            .word(&format!("wOTPartyMon{slot}ID"))?,
        outgoing
    );
    Ok(())
}
both_sides!(restores_reserved_bytes_in_the_first_members_id, reserved(1));
both_sides!(restores_reserved_bytes_in_the_sixth_members_id, reserved(6));

fn patched_bytes(side: Side, bytes: [u8; 3]) -> Result<()> {
    // Use the PP array in the sixth record, inside the second patch
    // region on all four builds. This synthetic record tests bytes only.
    let mut a = console(side, vec![mon(MEW, MOVES); 6])?;
    a.write("wPartyMon6PP", &bytes)?;
    let b = console(side.other(), mon(EEVEE, MOVES))?;
    let club = if side == Player {
        CableClub::new(a, b)?
    } else {
        CableClub::new(b, a)?
    };
    let c = exchange(club, Colosseum)?;
    assert_eq!(c.emulator(side.other()).read("wOTPartyMon6PP")?, bytes);
    Ok(())
}
#[test]
fn the_last_player_member_keeps_fe_fd_and_ff_in_order() -> Result<()> {
    patched_bytes(Player, [0xfe, 0xfd, 0xff])
}
#[test]
fn the_last_opponent_member_keeps_ff_fd_and_fe_in_order() -> Result<()> {
    patched_bytes(Opponent, [0xff, 0xfd, 0xfe])
}

#[test]
fn the_opening_has_a_two_way_packet_with_the_battle_header() -> Result<()> {
    let c = received()?;
    assert!(c.bytes().contains(&LinkByte {
        player: 0x85,
        opponent: Some(0x85)
    }));
    Ok(())
}

#[test]
fn each_console_sees_the_other_trainers_name() -> Result<()> {
    let c = received()?;
    assert_eq!(
        c.emulator(Player).read("wOTPlayerName")?,
        [0x8f, 0x81, 0x50]
    );
    assert_eq!(
        c.emulator(Opponent).read("wOTPlayerName")?,
        [0x8f, 0x80, 0x50]
    );
    Ok(())
}

fn resource(side: Side, item: Item, pp: u8) -> Result<()> {
    let holder = mon(RAICHU, [SPLASH, TACKLE]).item(item).pp(TACKLE, pp);
    let other = mon(SNORLAX, [TACKLE, SPLASH]);
    let club = if side == Player {
        pair(holder, other)?
    } else {
        pair(other, holder)?
    };
    let c = exchange(club, Colosseum)?;
    let remote = c.party(side.other(), Opponent, 1)?;
    assert_eq!(remote.item, item);
    assert_eq!(remote.pp(TACKLE), pp);
    Ok(())
}

both_sides!(
    a_held_berry_reaches_the_remote_team,
    resource(item::BERRY, 35)
);
both_sides!(an_empty_item_slot_stays_empty, resource(item::NO_ITEM, 35));
both_sides!(a_spent_move_has_no_pp, resource(item::NO_ITEM, 0));
both_sides!(the_last_pp_crosses_the_cable, resource(item::NO_ITEM, 1));

fn trading(side: Side) -> Result<()> {
    let c = exchange(teams()?, TradeCenter)?;
    assert!(c.bytes().contains(&LinkByte {
        player: 0x75,
        opponent: Some(0x75)
    }));
    for slot in 1..=6 {
        assert_eq!(
            c.party(side.other(), Opponent, slot)?,
            c.party(side, Player, slot)?
        );
    }
    Ok(())
}

both_sides!(the_trade_center_receives_all_six_members, trading());

gen3_only! {
    fn high(side: Side) -> Result<()> {
        // FD through FF are also the low bytes of real species and moves.
        let send = [
            mon(GROVYLE, [UPROAR]).item(item::MIRACLEBERRY),
            mon(SCEPTILE, [STOCKPILE]),
            mon(TORCHIC, [SPIT_UP]),
            mon(COMBUSKEN, [SWALLOW]),
            mon(BLAZIKEN, [HEAT_WAVE]),
            mon(MUDKIP, [HAIL]).item(item::MINT_BERRY),
        ];
        let other = mon(MEW, MOVES);
        let club = if side == Player { pair(send, other)? } else { pair(other, send)? };
        let c = exchange(club, Colosseum)?;
        for slot in 1..=6 {
            assert_eq!(c.party(side.other(), Opponent, slot)?, c.party(side, Player, slot)?);
        }
        Ok(())
    }
    both_sides!(permanent_indexes_cross_the_reserved_bytes, high());
}
