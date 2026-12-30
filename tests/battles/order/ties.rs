use super::*;

fn tie(action: Move, roll: u8, first: Side) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [action]), mon(MEW, [action]))?;
    assert_eq!(b.player().speed, b.opponent().speed);
    let t = b.speed_tie_roll(roll).turn(action, action)?;
    let order = t.order.expect("missing comparison");
    assert_eq!(order.priority(Player), order.priority(Opponent));
    assert_eq!(order.tie_roll, Some(roll));
    assert_eq!(t.first, first);
    Ok(())
}

#[test]
fn splash_on_roll_0() -> Result<()> {
    tie(SPLASH, 0, Player)
}

#[test]
fn splash_on_roll_127() -> Result<()> {
    tie(SPLASH, 127, Player)
}

#[test]
fn splash_on_roll_128() -> Result<()> {
    tie(SPLASH, 128, Opponent)
}

#[test]
fn splash_on_roll_255() -> Result<()> {
    tie(SPLASH, 255, Opponent)
}

#[test]
fn quick_attack_on_roll_0() -> Result<()> {
    tie(QUICK_ATTACK, 0, Player)
}

#[test]
fn quick_attack_on_roll_127() -> Result<()> {
    tie(QUICK_ATTACK, 127, Player)
}

#[test]
fn quick_attack_on_roll_128() -> Result<()> {
    tie(QUICK_ATTACK, 128, Opponent)
}

#[test]
fn quick_attack_on_roll_255() -> Result<()> {
    tie(QUICK_ATTACK, 255, Opponent)
}

#[test]
fn protect_on_roll_0() -> Result<()> {
    tie(PROTECT, 0, Player)
}

#[test]
fn protect_on_roll_127() -> Result<()> {
    tie(PROTECT, 127, Player)
}

#[test]
fn protect_on_roll_128() -> Result<()> {
    tie(PROTECT, 128, Opponent)
}

#[test]
fn protect_on_roll_255() -> Result<()> {
    tie(PROTECT, 255, Opponent)
}

#[test]
fn counter_on_roll_0() -> Result<()> {
    tie(COUNTER, 0, Player)
}

#[test]
fn counter_on_roll_127() -> Result<()> {
    tie(COUNTER, 127, Player)
}

#[test]
fn counter_on_roll_128() -> Result<()> {
    tie(COUNTER, 128, Opponent)
}

#[test]
fn counter_on_roll_255() -> Result<()> {
    tie(COUNTER, 255, Opponent)
}

fn untied(side: Side, attack: Move, opposing: Move, first: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [attack]), mon(MEW, [opposing]))?;
    let t = play(&mut b, side, attack, opposing)?;
    assert_eq!(t.order.unwrap().tie_roll, None);
    assert_eq!(t.first == side, first);
    Ok(())
}
both_sides!(
    a_higher_tier_breaks_a_speed_tie,
    untied(QUICK_ATTACK, SPLASH, true)
);
both_sides!(
    a_lower_tier_loses_a_speed_tie,
    untied(COUNTER, SPLASH, false)
);
