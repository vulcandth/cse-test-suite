//! Start the real timer, then supply the clock snapshot the overworld
//! would have read from the cartridge on each check.
use super::*;
use cse_test_suite::{Emulator, Rom};

fn start(at: [u8; 4]) -> Result<Emulator> {
    let mut b = Emulator::new(crate::PROFILE, Player)?;
    b.call("GiveParkBalls")?;
    b.write("wBugContestStartTime", &at)?;
    Ok(b)
}

fn advance(b: &mut Emulator, [day, hour, minute, second]: [u8; 4]) -> Result<()> {
    b.set("wCurDay", day)?;
    b.set("hHours", hour)?;
    b.set("hMinutes", minute)?;
    b.set("hSeconds", second)
}

fn check(b: &mut Emulator, at: [u8; 4]) -> Result<(bool, [u8; 2])> {
    advance(b, at)?;
    let expired = b.call("CheckBugContestTimer")?.f & 0x10 != 0;
    assert_eq!(b.read("wBugContestStartTime")?, at);
    Ok((expired, b.read("wBugContestMinsRemaining")?))
}

#[test]
fn officer_issues_balls_clears_the_entry_and_starts_the_clock() -> Result<()> {
    let mut b = contest(1).previous_entry(target()).roster()?;
    assert_ne!(b.byte("wContestMonSpecies")?, 0);
    b.call("GiveParkBalls")?;
    assert_eq!(b.byte("wContestMonSpecies")?, 0);
    assert_eq!(b.byte("wParkBallsRemaining")?, 20);
    assert_eq!(b.read("wBugContestMinsRemaining")?, [20, 0]);
    assert_eq!(
        b.read("wBugContestStartTime")?,
        [
            b.byte("wCurDay")?,
            b.byte("hHours")?,
            b.byte("hMinutes")?,
            b.byte("hSeconds")?
        ]
    );
    Ok(())
}

macro_rules! elapsed {
    ($($name:ident: $to:expr => $expected:expr),+ $(,)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            let mut b = start([2, 10, 0, 0])?;
            assert_eq!(check(&mut b, $to)?, $expected);
            Ok(())
        }
    )+};
}

// Crystal signals timeout on underflow. A display of 0:00 can still
// mean that the last whole second has just been consumed.
elapsed! {
    same_second: [2, 10, 0, 0] => (false, [20, 0]),
    borrow_a_minute: [2, 10, 0, 1] => (false, [19, 59]),
    one_minute: [2, 10, 1, 0] => (false, [19, 0]),
    one_second_left: [2, 10, 19, 59] => (false, [0, 1]),
    exactly_twenty_minutes: [2, 10, 20, 0] => (false, [0, 0]),
    one_second_over: [2, 10, 20, 1] => (true, [0, 0]),
    one_minute_over: [2, 10, 21, 0] => (true, [0, 0]),
    one_hour: [2, 11, 0, 0] => (true, [0, 0]),
    next_day_same_time: [3, 10, 0, 0] => (true, [0, 0]),
}

#[test]
fn two_seconds_across_the_hour() -> Result<()> {
    let mut b = start([2, 10, 59, 59])?;
    assert_eq!(check(&mut b, [2, 11, 0, 1])?, (false, [19, 58]));
    Ok(())
}

#[test]
fn two_seconds_across_midnight() -> Result<()> {
    let mut b = start([2, 23, 59, 59])?;
    assert_eq!(check(&mut b, [3, 0, 0, 1])?, (false, [19, 58]));
    Ok(())
}

#[test]
fn two_seconds_across_the_twenty_week_wrap() -> Result<()> {
    let mut b = start([139, 23, 59, 59])?;
    assert_eq!(check(&mut b, [0, 0, 0, 1])?, (false, [19, 58]));
    Ok(())
}

#[test]
fn successive_polls_subtract_only_new_time() -> Result<()> {
    let mut b = start([2, 14, 40, 32])?;
    assert_eq!(check(&mut b, [2, 14, 40, 57])?, (false, [19, 35]));
    assert_eq!(check(&mut b, [2, 14, 40, 57])?, (false, [19, 35]));
    assert_eq!(check(&mut b, [2, 15, 0, 31])?, (false, [0, 1]));
    assert_eq!(check(&mut b, [2, 15, 0, 32])?, (false, [0, 0]));
    assert_eq!(check(&mut b, [2, 15, 0, 33])?, (true, [0, 0]));
    Ok(())
}

fn overworld() -> Result<Emulator> {
    let mut b = start([2, 10, 0, 0])?;
    b.set("wStatusFlags2", 1 << 2)?; // STATUSFLAGS2_BUG_CONTEST_TIMER_F
    advance(&mut b, [2, 10, 20, 1])?;
    Ok(b)
}

#[test]
fn timeout_queues_the_contest_over_script() -> Result<()> {
    let mut b = overworld()?;
    assert_ne!(b.call("CheckTimeEvents")?.f & 0x10, 0);
    let script = Rom::configured(crate::PROFILE)?.symbol("BugCatchingContestOverScript")?;
    assert_eq!(u16::from(b.byte("wScriptBank")?), script.bank);
    assert_eq!(u16::from_le_bytes(b.read("wScriptPos")?), script.address);
    Ok(())
}

#[test]
fn before_timeout_the_overworld_leaves_the_script_alone() -> Result<()> {
    let mut b = overworld()?;
    advance(&mut b, [2, 10, 19, 59])?;
    let before = b.read::<2>("wScriptPos")?;
    assert_eq!(b.call("CheckTimeEvents")?.f & 0x10, 0);
    assert_eq!(b.read("wScriptPos")?, before);
    assert_eq!(b.read("wBugContestMinsRemaining")?, [0, 1]);
    Ok(())
}

#[test]
fn a_link_session_does_not_trigger_a_map_script() -> Result<()> {
    let mut b = overworld()?;
    b.set("wLinkMode", 2)?;
    let before = b.read::<2>("wScriptPos")?;
    assert_eq!(b.call("CheckTimeEvents")?.f & 0x10, 0);
    assert_eq!(b.read("wScriptPos")?, before);
    assert_eq!(b.read("wBugContestMinsRemaining")?, [20, 0]);
    Ok(())
}
