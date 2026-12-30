//! At level 7 the wild award equals the species' base experience.
//! Dragon Rage finishes any 1 HP target in these two type charts.
//! Each row gives base experience, six CSE EVs and (where applicable)
//! original Crystal's HP, Attack, Defense, Speed and Special awards.
//! The inputs come from the Generation III yield and II/III stat tables
//! cited in docs/sources.md, independently of the games under test.
use super::*;

fn knockout(species: Species) -> Result<(Battle, u32)> {
    let mut b = Battle::wild(
        mon(MEW, [DRAGON_RAGE]),
        mon(species, [SPLASH]).level(7).hp(1),
    )?;
    let before = b.experience(Player, 1)?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    let gain = b.experience(Player, 1)? - before;
    Ok((b, gain))
}

fn experience(species: Species, expected: u32) -> Result<()> {
    let (_, gain) = knockout(species)?;
    assert_eq!(gain, expected);
    Ok(())
}

fn effort(species: Species, evs: [u16; 6], original: &[u16]) -> Result<()> {
    let (b, _) = knockout(species)?;
    let gain = b.training(Player, 1)?;
    let expected = if gain.len() == 5 { original } else { &evs };
    assert_eq!(gain, expected);
    Ok(())
}

macro_rules! check_award {
    (core_multiplier, $test:item) => {
        core_only! {
            #[ignore = "Core can double a second EV award. See docs/regressions.md."]
            $test
        }
        gen3_only! { $test }
    };
    (ev_yield, $test:item) => {
        #[ignore = "The species has a different EV yield. See docs/regressions.md."]
        $test
    };
    (base_exp, $test:item) => {
        #[ignore = "The species has a different base experience. See docs/regressions.md."]
        $test
    };
    ($test:item) => {
        $test
    };
}

macro_rules! awards {
    ($($name:ident, $species:ident, $exp:literal $(=> $xp:ident)?, $evs:expr $(=> $ev:ident)?, $original:expr;)+) => {
        $(
            mod $name {
                use super::*;
                check_award! {
                    $($xp,)?
                    #[test]
                    fn base_experience() -> Result<()> {
                        experience($species, $exp)
                    }
                }
                check_award! {
                    $($ev,)?
                    #[test]
                    fn effort_points() -> Result<()> {
                        effort($species, $evs, &$original)
                    }
                }
            }
        )+
    };
}

mod johto;
mod kanto;
gen3_only! {
    mod hoenn;
}
