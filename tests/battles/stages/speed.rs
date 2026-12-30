use super::*;

// Mew has 120 Speed. Use the per-generation stage multipliers and discard the remainder.
fn speed(side: Side, stage: i8, expected: u16) -> Result<()> {
    let b = Battle::builder(user(), user())
        .stage(side, Speed, stage)
        .start()?;
    assert_eq!(b.state().active(side).speed, expected);
    assert_eq!(b.state().active(side.other()).speed, 120);
    Ok(())
}

macro_rules! speed_at {
    ($name:ident, $stage:expr, $expected:expr $(,$reason:literal)?) => {
        mod $name {
            use super::*;
            #[test]
            $(#[ignore = $reason])?
            fn player() -> Result<()> {
                speed(Player, $stage, $expected)
            }
            #[test]
            $(#[ignore = $reason])?
            fn opponent() -> Result<()> {
                speed(Opponent, $stage, $expected)
            }
        }
    };
}

speed_at!(minus_six, -6, 30);
core_only! {speed_at!(minus_five, -5, 33);}
gen3_only! { speed_at!(minus_five, -5, 34,"Gen3 uses the rounded Core Speed percentage"); }
core_only! {speed_at!(minus_four, -4, 39);}
gen3_only! { speed_at!(minus_four, -4, 40,"Gen3 uses the rounded Core Speed percentage"); }
speed_at!(minus_three, -3, 48);
speed_at!(minus_two, -2, 60);
core_only! {speed_at!(minus_one, -1, 79);}
gen3_only! { speed_at!(minus_one, -1, 80,"Gen3 uses the rounded Core Speed percentage"); }
speed_at!(neutral, 0, 120);
speed_at!(plus_one, 1, 180);
speed_at!(plus_two, 2, 240);
speed_at!(plus_three, 3, 300);
speed_at!(plus_four, 4, 360);
speed_at!(plus_five, 5, 420);
speed_at!(plus_six, 6, 480);

fn order(side: Side, stage: i8, expected: Side) -> Result<()> {
    let mut b = Battle::builder(user(), foe())
        .stage(side, Speed, stage)
        .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, expected);
    Ok(())
}

#[test]
fn a_two_stage_drop_keeps_mew_ahead() -> Result<()> {
    order(Player, -2, Player)
}

#[test]
fn a_three_stage_drop_puts_mew_behind() -> Result<()> {
    order(Player, -3, Opponent)
}

#[test]
fn a_two_stage_boost_keeps_snorlax_behind() -> Result<()> {
    order(Opponent, 2, Player)
}

#[test]
fn a_three_stage_boost_puts_snorlax_ahead() -> Result<()> {
    order(Opponent, 3, Opponent)
}

#[test]
fn paralysis_quarters_speed_after_the_boost() -> Result<()> {
    let b = Battle::builder(user().status(Status::Paralysis), foe())
        .stage(Player, Speed, 1)
        .start()?;
    assert_eq!(b.player().speed, 45);
    Ok(())
}

#[test]
fn burn_preserves_the_full_boost() -> Result<()> {
    let b = Battle::builder(user().status(Status::Burn), foe())
        .stage(Player, Speed, 1)
        .start()?;
    assert_eq!(b.player().speed, 180);
    Ok(())
}
