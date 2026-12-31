//! Only the retained catch is handed over, after the officer returns
//! any reserves and the event script awards the prize.
use super::*;
use item::{BERRY, EVERSTONE, GOLD_BERRY, METAL_COAT, SUN_STONE};
fn start(size: usize, occupied: u16, prize: Item) -> Result<Battle> {
    let mut builder = contest(20).storage(1, occupied).pokedex().bag([(prize, 1)]);
    if size > 1 {
        builder = builder.leave_with_officer(vec![
            mon(PIKACHU, [GROWL, THUNDERSHOCK])
                .item(METAL_COAT)
                .hp(12);
            size - 1
        ]);
    }
    let b = builder.start()?;
    assert_eq!(b.party_count()?, 1);
    Ok(b)
}
fn check_reserves(b: &Battle, size: usize) -> Result<()> {
    for i in 2..=size as u8 {
        let m = b.party(Player, i)?;
        assert_eq!(m.species, PIKACHU);
        assert_eq!(m.item, METAL_COAT);
        assert_eq!(m.hp, 12);
        assert_eq!(m.moves, [GROWL, THUNDERSHOCK, NO_MOVE, NO_MOVE]);
    }
    Ok(())
}
fn collect(size: usize, occupied: u16, place: u8, field: Field) -> Result<()> {
    let prize = [BERRY, SUN_STONE, EVERSTONE, GOLD_BERRY, BERRY][place as usize];
    let mut b = start(size, occupied, prize)?;
    good(&mut b).turn(ParkBall, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party_count()?, 1);
    let before = b.contest_entry()?.expect("retained catch");
    if place != 0 {
        b.contest_prize(place)?;
        assert_eq!(b.quantity(prize)?, 2);
    }
    let result = b.claim_entry()?;
    assert_eq!(
        result,
        if size == 6 {
            ContestResult::Boxed
        } else {
            ContestResult::Party
        }
    );
    check_reserves(&b, size)?;
    assert_eq!(b.party_count()?, (size + 1).min(6) as u8);
    let (m, mut raw, nickname) = if size == 6 {
        let box_number = (occupied / 20 + 1) as u8;
        let slot = (occupied % 20 + 1) as u8;
        let boxed = b.boxed(box_number, slot)?.expect("entry in storage");
        (boxed.member, boxed.caught_data, boxed.nickname)
    } else {
        let slot = (size + 1) as u8;
        let party = b.party(Player, slot)?;
        let caught = b
            .emulator()
            .read::<3>(&format!("wPartyMon{slot}CaughtData"))?;
        let name = b
            .emulator()
            .read::<11>(&format!("wPartyMon{slot}Nickname"))?;
        (party, caught, name)
    };
    assert_eq!(m.species, SCYTHER);
    assert_eq!(m.level, 14);
    assert!(b.contest_entry()?.is_none());
    assert!(b.caught(SCYTHER)?);
    match field {
        Field::Member => assert_eq!(m, before),
        Field::Name => assert_eq!(
            &nickname[..8],
            &[0x92, 0x82, 0x98, 0x93, 0x87, 0x84, 0x91, 0x50]
        ),
        Field::Metadata => {
            let expected = if crate::GEN == 2 {
                raw[2] = 0;
                [0x40 | 14, 0x13, 0]
            } else {
                [0x40 | 20, 14, 0x13]
            };
            assert_eq!(raw, expected);
        }
    }
    Ok(())
}
enum Field {
    Member,
    Name,
    Metadata,
}
fn none(size: usize) -> Result<()> {
    let mut b = start(size, 0, BERRY)?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.claim_entry()?, ContestResult::NoCatch);
    check_reserves(&b, size)?;
    assert_eq!(b.party_count()?, size as u8);
    assert!(!b.caught(SCYTHER)?);
    Ok(())
}
#[test]
fn party_of_1_without_an_entry() -> Result<()> {
    none(1)
}

#[test]
fn party_of_1_without_prize_member() -> Result<()> {
    collect(1, 0, 0, Field::Member)
}

#[test]
fn party_of_1_without_prize_metadata() -> Result<()> {
    collect(1, 0, 0, Field::Metadata)
}

#[test]
fn party_of_1_without_prize_name() -> Result<()> {
    collect(1, 0, 0, Field::Name)
}

#[test]
fn party_of_2_without_an_entry() -> Result<()> {
    none(2)
}

#[test]
fn party_of_2_without_prize_member() -> Result<()> {
    collect(2, 0, 0, Field::Member)
}

#[test]
fn party_of_2_without_prize_metadata() -> Result<()> {
    collect(2, 0, 0, Field::Metadata)
}

#[test]
fn party_of_2_without_prize_name() -> Result<()> {
    collect(2, 0, 0, Field::Name)
}

#[test]
fn party_of_5_without_an_entry() -> Result<()> {
    none(5)
}

#[test]
fn party_of_5_without_prize_member() -> Result<()> {
    collect(5, 0, 0, Field::Member)
}

#[test]
fn party_of_5_first_place_member() -> Result<()> {
    collect(5, 0, 1, Field::Member)
}

#[test]
fn party_of_5_second_place_member() -> Result<()> {
    collect(5, 0, 2, Field::Member)
}

#[test]
fn party_of_5_third_place_member() -> Result<()> {
    collect(5, 0, 3, Field::Member)
}

#[test]
fn party_of_5_consolation_member() -> Result<()> {
    collect(5, 0, 4, Field::Member)
}

#[test]
fn party_of_5_without_prize_metadata() -> Result<()> {
    collect(5, 0, 0, Field::Metadata)
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_5_first_place_metadata() -> Result<()> {
        collect(5, 0, 1, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_5_second_place_metadata() -> Result<()> {
        collect(5, 0, 2, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_5_third_place_metadata() -> Result<()> {
        collect(5, 0, 3, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_5_consolation_metadata() -> Result<()> {
        collect(5, 0, 4, Field::Metadata)
    }
}

#[test]
fn party_of_5_without_prize_name() -> Result<()> {
    collect(5, 0, 0, Field::Name)
}

#[test]
fn party_of_5_first_place_name() -> Result<()> {
    collect(5, 0, 1, Field::Name)
}

#[test]
fn party_of_5_second_place_name() -> Result<()> {
    collect(5, 0, 2, Field::Name)
}

#[test]
fn party_of_5_third_place_name() -> Result<()> {
    collect(5, 0, 3, Field::Name)
}

#[test]
fn party_of_5_consolation_name() -> Result<()> {
    collect(5, 0, 4, Field::Name)
}

#[test]
fn party_of_6_without_an_entry() -> Result<()> {
    none(6)
}

#[test]
fn party_of_6_without_prize_member() -> Result<()> {
    collect(6, 0, 0, Field::Member)
}

#[test]
fn party_of_6_first_place_member() -> Result<()> {
    collect(6, 0, 1, Field::Member)
}

#[test]
fn party_of_6_second_place_member() -> Result<()> {
    collect(6, 0, 2, Field::Member)
}

#[test]
fn party_of_6_third_place_member() -> Result<()> {
    collect(6, 0, 3, Field::Member)
}

#[test]
fn party_of_6_consolation_member() -> Result<()> {
    collect(6, 0, 4, Field::Member)
}

#[test]
fn party_of_6_without_prize_metadata() -> Result<()> {
    collect(6, 0, 0, Field::Metadata)
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_6_first_place_metadata() -> Result<()> {
        collect(6, 0, 1, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_6_second_place_metadata() -> Result<()> {
        collect(6, 0, 2, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_6_third_place_metadata() -> Result<()> {
        collect(6, 0, 3, Field::Metadata)
    }
}

gen3_regression! {
    "The contest prize overwrites the captured ball. See docs/regressions.md.",
    #[test]
    fn party_of_6_consolation_metadata() -> Result<()> {
        collect(6, 0, 4, Field::Metadata)
    }
}

#[test]
fn party_of_6_without_prize_name() -> Result<()> {
    collect(6, 0, 0, Field::Name)
}

#[test]
fn party_of_6_first_place_name() -> Result<()> {
    collect(6, 0, 1, Field::Name)
}

#[test]
fn party_of_6_second_place_name() -> Result<()> {
    collect(6, 0, 2, Field::Name)
}

#[test]
fn party_of_6_third_place_name() -> Result<()> {
    collect(6, 0, 3, Field::Name)
}

#[test]
fn party_of_6_consolation_name() -> Result<()> {
    collect(6, 0, 4, Field::Name)
}

#[test]
fn storage_with_19_occupied() -> Result<()> {
    collect(6, 19, 1, Field::Member)
}

#[test]
fn storage_with_20_occupied() -> Result<()> {
    collect(6, 20, 1, Field::Member)
}

#[test]
fn storage_with_156_occupied() -> Result<()> {
    collect(6, 156, 1, Field::Member)
}

#[test]
fn storage_with_157_occupied() -> Result<()> {
    collect(6, 157, 1, Field::Member)
}

#[test]
fn storage_with_159_occupied() -> Result<()> {
    collect(6, 159, 1, Field::Member)
}

#[test]
fn storage_with_160_occupied() -> Result<()> {
    collect(6, 160, 1, Field::Member)
}

#[test]
fn storage_with_299_occupied() -> Result<()> {
    collect(6, 299, 1, Field::Member)
}
