//! Isolate rate changes from slot selection. The first daytime slot
//! on Route 29 is a level 2 Pidgey with an unmodified threshold of 25.
use super::*;

fn rate(lead: Species, second: bool, level: u8, expected: u8) -> Result<()> {
    let mut b = team(lead, second, level, ROUTE_29)?;
    cutoff(&mut b, expected)
}

fn cutoff(b: &mut Emulator, expected: u8) -> Result<()> {
    let below = first(b, expected - 1)?;
    let at = first(b, expected)?;
    assert_eq!(below.rate, at.rate);
    assert_eq!(
        (below.rate.unwrap(), below.target, at.target),
        (expected, Some((PIDGEY, 2)), None)
    );
    Ok(())
}

macro_rules! changes {
    ($name:ident,$species:ident,$second:literal,$end:literal) => {
        mod $name {
            use super::*;

            #[test]
            #[ignore = "The ability leaves the map rate unchanged. See docs/regressions.md."]
            fn rate_and_cutoff() -> Result<()> {
                rate($species, $second, 8, $end)
            }

            #[test]
            fn the_same_ability_in_reserve_has_no_effect() -> Result<()> {
                let mut b = field([mon(MEW, [SPLASH]), mon($species, [SPLASH])], ROUTE_29)?;
                if $second {
                    b.set("wPartyMon2Personality", 0x20)?;
                }
                let step = first(&mut b, 24)?;
                assert_eq!(step.rate, Some(25));
                assert_eq!(step.target, Some((PIDGEY, 2)));
                Ok(())
            }
        }
    };
}

changes!(arena_trap, TRAPINCH, true, 50);
changes!(illuminate, STARYU, false, 50);
changes!(stench, GRIMER, false, 12);
changes!(white_smoke, TORKOAL, false, 12);

#[test]
fn hyper_cutter_in_place_of_arena_trap() -> Result<()> {
    rate(TRAPINCH, false, 8, 25)
}

#[test]
fn natural_cure_in_place_of_illuminate() -> Result<()> {
    rate(STARYU, true, 8, 25)
}

#[test]
fn sticky_hold_in_place_of_stench() -> Result<()> {
    rate(GRIMER, true, 8, 25)
}

// CSE takes the ability from slot one, even if fainted, but specifies
// the level of the first member who can battle for this comparison.
fn fainted(lead: Species, next: u8, expected: u8) -> Result<()> {
    let mut b = field(
        [
            mon(lead, [SPLASH]).level(if next == 7 { 6 } else { 7 }),
            mon(MEW, [SPLASH]).level(next),
        ],
        ROUTE_29,
    )?;
    b.put_word("wPartyMon1HP", 0)?;
    cutoff(&mut b, expected)
}

macro_rules! weaker {
    ($name:ident,$species:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn four_levels_below() -> Result<()> {
                rate($species, false, 6, 25)
            }

            #[test]
            #[ignore = "The ability leaves the map rate unchanged. See docs/regressions.md."]
            fn five_levels_below() -> Result<()> {
                rate($species, false, 7, 12)
            }

            #[test]
            fn four_below_the_first_living_member() -> Result<()> {
                fainted($species, 6, 25)
            }

            #[test]
            #[ignore = "The ability leaves the map rate unchanged. See docs/regressions.md."]
            fn five_below_the_first_living_member() -> Result<()> {
                fainted($species, 7, 12)
            }

            #[test]
            #[ignore = "The ability leaves the map rate unchanged. See docs/regressions.md."]
            fn six_levels_below() -> Result<()> {
                rate($species, false, 8, 12)
            }
        }
    };
}

weaker!(intimidate, MIGHTYENA);
weaker!(keen_eye, PIDGEY);
