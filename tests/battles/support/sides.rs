// Each side has a separate test name, battle, and test result.
macro_rules! both_sides {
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
                $check(cse_test_suite::Side::Enemy, $($arg),*)
            }
        }
    };
}

pub(crate) use both_sides;
