use super::*;

fn check(level: u8, steps: u8, slot: u8, encounter: bool) -> Result<()> {
    let mut party = vec![mon(MEW, [SPLASH]).level(25); 6];
    party[usize::from(slot - 1)] = mon(MEW, [SPLASH]).level(level);
    let mut b = field(party, ROUTE_38)?;
    // Start the walk with all members before this slot fainted.
    for i in 1..slot {
        b.put_word(&format!("wPartyMon{i}HP"), 0)?;
    }
    b.set("wRepelEffect", steps)?;
    let step = first(&mut b, 0)?;
    assert_eq!(step.rate, Some(25));
    assert_eq!(step.target, encounter.then_some((RATTATA, 16)));
    assert_eq!(b.byte("wRepelEffect")?, steps);
    Ok(())
}

macro_rules! position {
    ($name:ident,$slot:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn a_weaker_encounter_is_blocked() -> Result<()> {
                check(17, 1, $slot, false)
            }

            #[test]
            fn equal_levels_allow_the_encounter() -> Result<()> {
                check(16, 1, $slot, true)
            }

            #[test]
            fn a_stronger_encounter_is_allowed() -> Result<()> {
                check(15, 1, $slot, true)
            }

            #[test]
            fn no_steps_left_allows_a_weaker_opponent() -> Result<()> {
                check(17, 0, $slot, true)
            }
        }
    };
}

position!(first, 1);
position!(second, 2);
position!(third, 3);
position!(fourth, 4);
position!(fifth, 5);
position!(sixth, 6);
