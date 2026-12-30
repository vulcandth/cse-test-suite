use crate::support::prelude::*;

// The first action belongs to the side under test.
pub(crate) fn play(
    b: &mut Battle,
    side: Side,
    action: impl Into<Action>,
    other: impl Into<Action>,
) -> Result<Turn> {
    match side {
        Player => b.turn(action, other),
        Opponent => b.turn(other, action),
    }
}

pub(crate) fn battle(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<Battle> {
    builder(side, user, target).start()
}

pub(crate) fn builder(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> BattleBuilder {
    match side {
        Player => Battle::builder(user, target),
        Opponent => Battle::builder(target, user),
    }
}

// Check the active slot and party record together.
pub(crate) fn held(b: &Battle, side: Side, expected: Item) -> Result<()> {
    let user = b.state().active(side);
    assert_eq!(user.item, expected);
    assert_eq!(b.party(side, user.slot)?.item, expected);
    Ok(())
}

// Each side has a separate test name, battle, and test result.
macro_rules! both_sides {
    ($name:ident, $check:ident($($arg:expr),* $(,)?), ignore_gen3_player = $reason:literal $(,)?) => {
        core_only! { both_sides!($name, $check($($arg),*)); }
        gen3_only! { both_sides!($name, $check($($arg),*), ignore_player = $reason); }
    };
    ($name:ident, $check:ident($($arg:expr),* $(,)?), ignore_gen3_opponent = $reason:literal $(,)?) => {
        core_only! { both_sides!($name, $check($($arg),*)); }
        gen3_only! { both_sides!($name, $check($($arg),*), ignore_opponent = $reason); }
    };
    ($name:ident, $check:ident($($arg:expr),* $(,)?), ignore_gen3 = $reason:literal $(,)?) => {
        core_only! { both_sides!($name, $check($($arg),*)); }
        gen3_only! { both_sides!($name, $check($($arg),*), ignore_both = $reason); }
    };
    ($name:ident, $check:ident($($arg:expr),* $(,)?), ignore_core = $reason:literal $(,)?) => {
        core_only! { both_sides!($name, $check($($arg),*), ignore_both = $reason); }
        gen3_only! { both_sides!($name, $check($($arg),*)); }
    };
    (
        $name:ident, $check:ident($($arg:expr),* $(,)?)
        $(, ignore_both = $both:literal)?
        $(, ignore_player = $player:literal)?
        $(, ignore_opponent = $opponent:literal)?
        $(,)?
    ) => {
        mod $name {
            use super::*;

            #[test]
            $(#[ignore = $both])?
            $(#[ignore = $player])?
            fn player() -> cse_test_suite::Result<()> {
                $check(cse_test_suite::Side::Player, $($arg),*)
            }

            #[test]
            $(#[ignore = $both])?
            $(#[ignore = $opponent])?
            fn opponent() -> cse_test_suite::Result<()> {
                $check(cse_test_suite::Side::Opponent, $($arg),*)
            }
        }
    };
}

pub(crate) use both_sides;
