//! An ability roll below 128 selects a matching slot when one exists.
use super::*;

fn check(
    lead: Species,
    second: bool,
    map: (u8, u8),
    additional: &[u8],
    target: (Species, u8),
) -> Result<()> {
    let mut b = team(lead, second, 10, map)?;
    let step = grass(&mut b, 1, additional, 0)?;
    assert_eq!(step.rate, Some(25));
    assert_eq!(step.target, Some(target));
    assert_eq!(b.species_at("wTempWildMonSpecies")?, target.0);
    Ok(())
}

macro_rules! reroll {
    ($name:ident,$lead:ident,$map:ident,$normal:expr,$matching:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn first_success() -> Result<()> {
                check($lead, false, $map, &[0, 0], $matching)
            }

            #[test]
            fn last_success() -> Result<()> {
                check($lead, false, $map, &[127, 0], $matching)
            }

            #[test]
            fn first_failure_keeps_the_original_slot() -> Result<()> {
                check($lead, false, $map, &[128], $normal)
            }

            #[test]
            fn last_failure_keeps_the_original_slot() -> Result<()> {
                check($lead, false, $map, &[255], $normal)
            }

            #[test]
            fn no_matching_slot_keeps_the_first_choice() -> Result<()> {
                check($lead, false, ROUTE_29, &[0], (PIDGEY, 2))
            }
        }
    };
}

reroll!(
    static_lead,
    PIKACHU,
    ROUTE_38,
    (RATTATA, 16),
    (MAGNEMITE, 16)
);
reroll!(
    magnet_pull,
    NOSEPASS,
    ROUTE_38,
    (RATTATA, 16),
    (MAGNEMITE, 16)
);
reroll!(flash_fire, VULPIX, ROUTE_36, (PIDGEY, 4), (GROWLITHE, 5));

#[test]
fn sturdy_does_not_filter_for_steel() -> Result<()> {
    check(NOSEPASS, true, ROUTE_38, &[], (RATTATA, 16))
}

// Route 37 has two Growlithe with weights 30 and 10. The second draw
// replaces the first choice on 0..10 out of the new total of 40.
#[test]
fn take_the_second_matching_level() -> Result<()> {
    check(GROWLITHE, true, ROUTE_37, &[0, 0, 9], (GROWLITHE, 16))
}

#[test]
fn keep_the_first_matching_level() -> Result<()> {
    check(GROWLITHE, true, ROUTE_37, &[0, 0, 10], (GROWLITHE, 14))
}

#[test]
fn repel_compares_the_reselected_level() -> Result<()> {
    let mut b = team(VULPIX, false, 5, ROUTE_36)?;
    b.set("wRepelEffect", 1)?;
    let low = grass(&mut b, 1, &[128], 0)?;
    let high = grass(&mut b, 1, &[127, 0], 0)?;
    assert_eq!(low.target, None);
    assert_eq!(high.target, Some((GROWLITHE, 5)));
    Ok(())
}
