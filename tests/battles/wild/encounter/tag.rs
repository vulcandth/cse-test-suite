use super::*;
use item::{BERRY, CLEANSE_TAG, NO_ITEM};

fn holder(slot: usize, item: Item, fainted: bool) -> Result<()> {
    let mut party = vec![mon(MEW, [SPLASH]).item(BERRY); 6];
    party[slot - 1] = mon(MEW, [SPLASH]).item(item);
    let mut b = field(party, ROUTE_29)?;
    if fainted {
        b.put_word(&format!("wPartyMon{slot}HP"), 0)?;
    }
    let step = first(&mut b, 0)?;
    assert_eq!(step.target, Some((PIDGEY, 2)));
    assert_eq!(b.party_member(Player, slot as u8)?.item, item);
    let rate = match (item, crate::GEN, slot) {
        (CLEANSE_TAG, 2, _) => 12,
        (CLEANSE_TAG, 3, 1) => 16,
        _ => 25,
    };
    assert_eq!(step.rate.expect("encounter check"), rate);
    Ok(())
}

macro_rules! position {
    ($name:ident,$slot:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn a_berry_keeps_the_map_rate() -> Result<()> {
                holder($slot, BERRY, false)
            }

            #[test]
            fn an_empty_slot_keeps_the_map_rate() -> Result<()> {
                holder($slot, NO_ITEM, false)
            }

            gen3_regression! {
                "Gen3 applies the Core Cleanse Tag rule. See docs/regressions.md.",

                #[test]
                fn holding_cleanse_tag() -> Result<()> {
                    holder($slot, CLEANSE_TAG, false)
                }

                #[test]
                fn a_fainted_holder() -> Result<()> {
                    holder($slot, CLEANSE_TAG, true)
                }
            }
        }
    };
}

position!(lead, 1);
position!(second, 2);
position!(third, 3);
position!(fourth, 4);
position!(fifth, 5);
position!(sixth, 6);
