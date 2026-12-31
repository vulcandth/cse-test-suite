//! Run the connection, receptionist check and room comparison in both games.
use super::*;

fn check(a: LinkRoom, b: LinkRoom, mode: u8) -> Result<()> {
    let mut club = teams()?;
    assert_eq!(club.enter(a, b)?, [mode != 0; 2]);
    assert_eq!(
        club.bytes().first(),
        Some(&LinkByte {
            player: 1,
            opponent: Some(2)
        })
    );
    assert_eq!(club.emulator(Player).byte("hSerialConnectionStatus")?, 2);
    assert_eq!(club.emulator(Opponent).byte("hSerialConnectionStatus")?, 1);
    let request = |room| if room == TradeCenter { 0xd1 } else { 0xd2 };
    let packet = LinkByte {
        player: request(a),
        opponent: Some(request(b)),
    };
    assert!(club.bytes().windows(2).any(|bytes| bytes == [packet; 2]));
    for side in [Player, Opponent] {
        assert_eq!(club.emulator(side).byte("wLinkMode")?, mode);
    }
    if mode == 0 {
        assert!(club.exchange_parties().is_err());
    }
    Ok(())
}

#[test]
fn matching_battle_requests_can_enter() -> Result<()> {
    check(Colosseum, Colosseum, 3)
}

#[test]
fn matching_trade_requests_can_enter() -> Result<()> {
    check(TradeCenter, TradeCenter, 2)
}

#[test]
fn a_battle_request_cannot_join_a_trade() -> Result<()> {
    check(TradeCenter, Colosseum, 0)
}

#[test]
fn a_trade_request_cannot_join_a_battle() -> Result<()> {
    check(Colosseum, TradeCenter, 0)
}

// CSE added CheckOtherPlayerGender after the original room comparison.
fn genders(left: u8, right: u8, room: LinkRoom) -> Result<()> {
    let mut a = console(Player, mon(SQUIRTLE, MOVES))?;
    let mut b = console(Opponent, mon(BULBASAUR, MOVES))?;
    a.set("wPlayerGender", left)?;
    b.set("wPlayerGender", right)?;
    let mut club = CableClub::new(a, b)?;
    assert_eq!(club.enter(room, room)?, [true; 2]);
    assert_eq!(club.emulator(Player).byte("wLinkOtherPlayerGender")?, right);
    assert_eq!(
        club.emulator(Opponent).byte("wLinkOtherPlayerGender")?,
        left
    );
    Ok(())
}

#[test]
fn colosseum_kris_on_external_clock() -> Result<()> {
    genders(0, 1, Colosseum)
}
#[test]
fn colosseum_kris_on_internal_clock() -> Result<()> {
    genders(1, 0, Colosseum)
}
#[test]
fn trade_center_two_kris_players() -> Result<()> {
    genders(1, 1, TradeCenter)
}
#[test]
fn trade_center_two_chris_players() -> Result<()> {
    genders(0, 0, TradeCenter)
}

#[test]
fn cannot_exchange_before_reception() -> Result<()> {
    let mut club = teams()?;
    assert!(club.exchange_parties().is_err());
    assert!(club.send_out().is_err());
    assert!(club.bytes().is_empty());
    Ok(())
}

#[test]
fn cannot_start_a_battle_in_the_trade_center() -> Result<()> {
    let mut club = exchange(teams()?, TradeCenter)?;
    let n = club.bytes().len();
    assert!(club.send_out().is_err());
    assert!(club.enter(Colosseum, Colosseum).is_err());
    assert!(club.exchange_parties().is_err());
    assert_eq!(club.bytes().len(), n);
    Ok(())
}
