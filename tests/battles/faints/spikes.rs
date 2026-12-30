use crate::support::prelude::*;

fn lead() -> Mon {
    mon(MAGIKARP, [SPLASH]).hp(40)
}

fn setter() -> Mon {
    mon(MEW, [SPIKES, SPLASH, DRAGON_RAGE])
}

fn reserve(hp: u16) -> Mon {
    mon(EEVEE, [SPLASH]).hp(hp)
}

fn last(side: Side, hp: u16, expected: Outcome) -> Result<()> {
    let team = [lead(), reserve(hp)];
    let mut b = match side {
        Player => Battle::new(team, setter())?,
        Opponent => Battle::new(setter(), team)?,
    };
    match side {
        Player => {
            b.turn(SPLASH, SPIKES)?;
            b.turn(SPLASH, DRAGON_RAGE)?;
        }
        Opponent => {
            b.turn(SPIKES, SPLASH)?;
            b.turn(DRAGON_RAGE, SPLASH)?;
        }
    }
    assert_eq!(b.state().outcome, expected);
    assert_eq!(b.state().active(side).hp, hp - 16);
    Ok(())
}

#[test]
fn spikes_take_the_last_player_member() -> Result<()> {
    last(Player, 16, Outcome::Lost)
}

#[test]
fn the_last_player_member_keeps_one_hp() -> Result<()> {
    last(Player, 17, Outcome::InProgress)
}

#[test]
fn spikes_take_the_last_opponent_member() -> Result<()> {
    last(Opponent, 16, Outcome::Won)
}

#[test]
fn the_last_opponent_member_keeps_one_hp() -> Result<()> {
    last(Opponent, 17, Outcome::InProgress)
}

fn chain(side: Side, hp: u16, slot: u8) -> Result<()> {
    let team = [lead(), reserve(hp), reserve(70)];
    let mut b = crate::support::sides::battle(side, team, setter())?;
    use crate::support::sides::play;
    play(&mut b, side, SPLASH, SPIKES)?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.active(side).slot, slot);
    assert_eq!(t.after.active(side).hp, if slot == 2 { 1 } else { 54 });
    if slot == 3 {
        assert!(b.party(side, 2)?.fainted());
    } else {
        assert_eq!(b.party(side, 3)?.hp, 70);
    }
    Ok(())
}

use crate::support::sides::both_sides;
both_sides!(spikes_force_another_replacement, chain(16, 3));
both_sides!(one_hp_keeps_the_second_reserve_on_the_bench, chain(17, 2));
