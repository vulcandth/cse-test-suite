//! Each test chooses both actions locally, then checks both views of
//! the turn after exchanging them over the cable.
use super::*;

fn attack(side: Side, movement: Move, reply: Move, first: Side) -> Result<()> {
    let mut b = start(side, mon(RAICHU, MOVES), mon(SNORLAX, MOVES))?;
    let t = play(&mut b, side, movement, reply)?;
    let expected = if first == Player {
        [(Player, movement), (Opponent, reply)]
    } else {
        [(Opponent, reply), (Player, movement)]
    };
    assert_eq!(t.view(side).messages.moves(), expected);
    synced(&t);
    Ok(())
}
both_sides!(
    tackle_follows_the_faster_member,
    attack(TACKLE, TACKLE, Player)
);
both_sides!(
    quick_attack_precedes_the_faster_member,
    attack(TACKLE, QUICK_ATTACK, Opponent)
);
both_sides!(
    splash_allows_the_remote_attack,
    attack(SPLASH, TACKLE, Player)
);

fn damage(side: Side) -> Result<()> {
    let mut b = start(side, mon(RAICHU, MOVES), mon(SNORLAX, MOVES))?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    let v = t.view(side);
    assert_eq!(v.hits.len(), 1);
    // Attack 110 and Defense 85 give 21 before variation. Core rotates
    // 213 right for 234/255. Gen3 takes its low nibble (5) for 90%.
    let damage = if crate::GEN == 2 { 19 } else { 18 };
    assert_eq!(v.hits[0].damage(), damage);
    assert_eq!(v.after.opponent.hp, 235 - damage);
    assert_eq!(t.view(side.other()).after.player.hp, 235 - damage);
    assert_eq!(v.after.player.hp, v.before.player.hp);
    synced(&t);
    Ok(())
}
both_sides!(tackle_removes_the_same_hp_on_both_consoles, damage());

#[test]
fn splash_does_not_add_a_hit_to_either_view() -> Result<()> {
    let t = ready()?.turn(SPLASH, SPLASH)?;
    for console in [Player, Opponent] {
        let v = t.view(console);
        assert!(v.hits.is_empty());
        let faster = console.other(); // Bulbasaur is on the second console.
        assert_eq!(
            v.messages.moves(),
            [(faster, SPLASH), (faster.other(), SPLASH)]
        );
        assert_eq!(v.after.player.hp, v.before.player.hp);
    }
    synced(&t);
    Ok(())
}

fn another(side: Side) -> Result<()> {
    let mut b = ready()?;
    let first = b.turn(SPLASH, SPLASH)?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.view(side).before, first.view(side).after);
    assert_eq!(t.view(side).after.turns, 2);
    assert_eq!(t.view(side).hits[0].movement, TACKLE);
    assert_eq!(first.view(side).hits.len(), 0);
    synced(&t);
    Ok(())
}
both_sides!(splash_permits_a_new_choice, another());

fn blocked(side: Side) -> Result<()> {
    let mut b = start(side, mon(SNORLAX, [PROTECT]), mon(RAICHU, [TACKLE]))?;
    let t = play(&mut b, side, PROTECT, TACKLE)?;
    let v = t.view(side);
    assert_eq!(v.messages.moves(), [(Player, PROTECT), (Opponent, TACKLE)]);
    assert!(v.hits.is_empty());
    assert_eq!(v.after.player.hp, v.before.player.hp);
    assert_eq!(v.after.opponent.pp(TACKLE), 34);
    synced(&t);
    Ok(())
}
both_sides!(protect_blocks_the_remote_attack, blocked());

fn paralysis(side: Side, held: Item, status: Status) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [THUNDER_WAVE]), wall().item(held))?;
    let t = play(&mut b, side, THUNDER_WAVE, SPLASH)?;
    let v = t.view(side);
    assert_eq!(v.after.opponent.status, status);
    assert_eq!(v.after.opponent.item, item::NO_ITEM);
    assert_eq!(t.view(side.other()).after.player.status, status);
    synced(&t);
    Ok(())
}
both_sides!(
    paralysis_remains_without_a_berry,
    paralysis(item::NO_ITEM, Status::Paralysis)
);
both_sides!(
    a_berry_cures_paralysis_in_each_view,
    paralysis(item::PRZCUREBERRY, Status::Healthy)
);

fn dig(side: Side) -> Result<()> {
    let mut b = start(side, mon(SANDSLASH, [DIG, SPLASH]), wall())?;
    let first = play(&mut b, side, DIG, SPLASH)?;
    assert!(first.view(side).after.player.underground());
    assert!(first.view(side.other()).after.opponent.underground());
    assert!(first.view(side).hits.is_empty());
    let second = play(&mut b, side, Continue, SPLASH)?;
    let v = second.view(side);
    assert_eq!(v.exchanges.len(), 1);
    assert_eq!(v.hits.len(), 1);
    assert_eq!(v.hits[0].movement, DIG);
    assert_eq!(
        v.after.player.pp(DIG) + 1,
        first.view(side).before.player.pp(DIG)
    );
    assert!(!v.after.player.underground());
    synced(&first);
    synced(&second);
    Ok(())
}
both_sides!(dig_continues_across_the_next_exchange, dig());

fn tie(roll: u8, first: Side) -> Result<()> {
    let mut b = pair(mon(RAICHU, MOVES), mon(RAICHU, MOVES))?.battle(Some([roll; 10]))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.view(Player).rolls, [roll]);
    assert_eq!(t.view(Player).messages.moves()[0].0, first);
    assert_eq!(t.view(Opponent).messages.moves()[0].0, first.other());
    synced(&t);
    Ok(())
}
#[test]
fn the_external_clock_wins_on_127() -> Result<()> {
    tie(127, Opponent)
}
#[test]
fn the_internal_clock_wins_on_128() -> Result<()> {
    tie(128, Player)
}
