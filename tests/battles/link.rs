//! Two consoles run the serial interrupts in each game. The party and
//! opening modules isolate the two existing-record send-out paths.
use crate::support::{prelude::*, sides::both_sides};
use cse_test_suite::{
    CableClub, Emulator, LinkAction, LinkBattle, LinkByte, LinkExchange, LinkRandom, LinkRoom,
    LinkRoom::*, LinkScore, LinkTurn,
};

mod choices;
mod club;
mod entry;
mod fixes;
mod opening;
mod parties;
mod party;
mod random;
mod records;
mod results;
mod simultaneous;
mod switches;
mod trade;
mod turns;

const MOVES: [Move; 4] = [SPLASH, TACKLE, DEFENSE_CURL, QUICK_ATTACK];
const STREAM: [u8; 10] = [215, 213, 196, 209, 207, 205, 203, 201, 199, 197];

pub(crate) fn console(side: Side, team: impl Into<Team>) -> Result<Emulator> {
    // The game will replace this dummy opponent during the transfer.
    let mut b = Battle::builder(team, mon(MEW, [SPLASH])).roster()?;
    let second = side == Opponent;
    b.set("wPlayerGender", u8::from(second))?;
    b.write(
        "wPlayerName",
        &[0x8f, if second { 0x81 } else { 0x80 }, 0x50],
    )?;
    b.put_word("wPlayerID", if second { 0xfefe } else { 0xfe01 })?;
    Ok(b)
}

fn pair(a: impl Into<Team>, b: impl Into<Team>) -> Result<CableClub> {
    CableClub::new(console(Player, a)?, console(Opponent, b)?)
}

fn teams() -> Result<CableClub> {
    let a = [
        mon(SQUIRTLE, MOVES).ot_id(0xfe01).item(item::BERRY),
        mon(PIKACHU, [TACKLE, SPLASH]).pp(TACKLE, 0),
        mon(SANDSHREW, [DIG, SPLASH]).status(Status::Poison),
        mon(MARILL, [SPLASH, TACKLE]).hp(1),
        mon(ESPEON, [PSYCHIC_M, SPLASH]).item(item::LEFTOVERS),
        mon(MEW, [SWIFT, SPLASH]).ot_id(0xfefd).happiness(0xfe),
    ];
    let b = [
        mon(BULBASAUR, MOVES).ot_id(0x02fe),
        mon(EEVEE, [SPLASH, TACKLE]).pp_ups(TACKLE, 3).pp(TACKLE, 1),
        mon(SANDSHREW, [DIG, SPLASH]).level(39),
        mon(CUBONE, [TACKLE, SPLASH]).item(item::THICK_CLUB),
        mon(FLAREON, [SPLASH, EMBER]).status(Status::Sleep(2)),
        mon(ABRA, [CONFUSION, SPLASH]).ot_id(0xfefe).happiness(0xff),
    ];
    pair(a, b)
}

fn exchange(mut club: CableClub, room: LinkRoom) -> Result<CableClub> {
    assert_eq!(club.enter(room, room)?, [true; 2]);
    club.exchange_parties()?;
    Ok(club)
}

fn start(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<LinkBattle> {
    let club = match side {
        Player => pair(user, target)?,
        Opponent => pair(target, user)?,
    };
    club.battle(Some(STREAM))
}

fn play(
    b: &mut LinkBattle,
    side: Side,
    action: impl Into<Action>,
    other: impl Into<Action>,
) -> Result<LinkTurn> {
    match side {
        Player => b.turn(action, other),
        Opponent => b.turn(other, action),
    }
}

fn ready() -> Result<LinkBattle> {
    teams()?.battle(Some(STREAM))
}

fn wall() -> Mon {
    mon(SNORLAX, [SPLASH]).level(100)
}

fn synced(t: &LinkTurn) {
    let a = t.view(Player);
    let b = t.view(Opponent);
    assert_eq!(a.rolls, b.rolls);
    assert_eq!(a.random, b.random);
    assert_eq!(a.after.weather, b.after.weather);
    assert_eq!(a.after.weather_turns, b.after.weather_turns);
    assert_eq!(a.exchanges.len(), b.exchanges.len());
    for (left, right) in a.exchanges.iter().zip(&b.exchanges) {
        assert_eq!(left.sent, right.received);
        assert_eq!(left.received, right.sent);
    }
    for side in [Player, Opponent] {
        let local = t.view(side);
        let here = &local.after.player;
        let there = &t.view(side.other()).after.opponent;
        assert_eq!(here.slot, there.slot);
        let mut expected = there.member;
        if here.hp == 0 {
            // Fainting changes friendship only on the owner's console.
            // Cleanup reloads its original value from the save.
            assert_eq!(expected.happiness, local.before.player.happiness);
            let cost = if local.after.opponent.level >= here.level + 30 {
                5
            } else {
                1
            };
            expected.happiness -= cost;
        }
        assert_eq!(here.member, expected);
        assert_eq!(here.types, there.types);
    }
    assert_eq!(a.hits.len(), b.hits.len());
    for (&hit, remote) in a.hits.iter().zip(&b.hits) {
        assert_eq!(
            Hit {
                user: hit.user.other(),
                target: hit.target.other(),
                ..hit
            },
            *remote
        );
    }
    let reflected: Vec<_> = a
        .messages
        .moves()
        .iter()
        .map(|&(s, m)| (s.other(), m))
        .collect();
    assert_eq!(reflected, b.messages.moves());
}
