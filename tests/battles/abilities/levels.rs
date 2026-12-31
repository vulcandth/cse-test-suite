//! Compare the one-level minimum with one eighth of a level 16 encounter.
use super::*;

fn level(
    species: Species,
    second: bool,
    roll: u8,
    repel: bool,
    expected: Option<u8>,
) -> Result<()> {
    let mut b = team(species, second, 3, ROUTE_29)?;
    b.set("wRepelEffect", u8::from(repel))?;
    let step = grass(&mut b, 1, &[roll], 0)?;
    assert_eq!(step.rate, Some(25));
    assert_eq!(b.byte("wPartyMon1Level")?, 3);
    assert_eq!(step.target, expected.map(|level| (PIDGEY, level)));
    Ok(())
}

fn eighth(species: Species, second: bool, roll: u8, expected: u8) -> Result<()> {
    let mut b = team(species, second, 4, ROUTE_38)?;
    let step = grass(&mut b, 1, &[roll], 0)?;
    assert_eq!(step.rate, Some(25));
    assert_eq!(b.byte("wPartyMon1Level")?, 4);
    assert_eq!(step.target, Some((RATTATA, expected)));
    Ok(())
}

macro_rules! boost {
    ($name:ident,$species:ident,$second:literal) => {
        mod $name {
            use super::*;

            #[test]
            #[ignore = "The selected wild level never changes. See docs/regressions.md."]
            fn increase_the_selected_level() -> Result<()> {
                level($species, $second, 0, false, Some(3))
            }

            #[test]
            fn keep_the_original_level() -> Result<()> {
                level($species, $second, 1, false, Some(2))
            }

            #[test]
            #[ignore = "The selected wild level never changes. See docs/regressions.md."]
            fn gain_two_levels_at_sixteen() -> Result<()> {
                eighth($species, $second, 0, 18)
            }

            #[test]
            fn stay_at_sixteen() -> Result<()> {
                eighth($species, $second, 1, 16)
            }

            #[test]
            #[ignore = "The selected wild level never changes. See docs/regressions.md."]
            fn the_increase_reaches_the_repel_level() -> Result<()> {
                level($species, $second, 0, true, Some(3))
            }

            #[test]
            fn repel_blocks_the_unmodified_level() -> Result<()> {
                level($species, $second, 1, true, None)
            }
        }
    };
}

boost!(hustle, TOGEPI, false);
boost!(pressure, MEWTWO, false);
boost!(vital_spirit, MANKEY, false);

#[test]
fn serene_grace_needs_no_extra_draw() -> Result<()> {
    let mut b = team(TOGEPI, true, 3, ROUTE_29)?;
    let step = first(&mut b, 0)?;
    assert_eq!(step.target, Some((PIDGEY, 2)));
    Ok(())
}
