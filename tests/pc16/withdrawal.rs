//! Pass a Pokémon from the second party slot through the actual box mover.
//! Check the bytes saved in SRAM separately from the party record on return.
use super::{storage::*, *};

pub(super) fn party(b: &mut Emulator, record: Record) -> Result<()> {
    record.prepare(b)?;
    let first = Pokemon.id(b, species::MEW.id())?;
    let second = b.byte("wBufferMonAltSpecies")?;
    b.set("wPartyCount", 2)?;
    b.write("wPartySpecies", &[first, second, 255])?;
    b.set("wPartyMon1Species", first)?;
    b.put_word("wPartyMon1HP", 140)?;
    b.set("wPartyMon1Level", 50)?;
    b.call_with("CopyBetweenPartyAndTemp", &[(BC, 2)])?;
    assert_eq!(b.byte("wPartyMon2Species")?, b.byte("wBufferMonSpecies")?);
    Ok(())
}

fn deposit(b: &mut Emulator, slot: u16) -> Result<()> {
    assert_eq!(swap(b, 2, slot)?, 0);
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.read::<2>("wPartySpecies")?[1], 255);
    assert_eq!(b.word("wPartyMon1HP")?, 140);
    let pointer = b.call_with("GetStorageBoxPointer", &[(BC, slot)])?;
    assert_eq!((pointer.d, pointer.e), (1, 1));
    Ok(())
}

fn withdraw(b: &mut Emulator, slot: u16) -> Result<()> {
    assert_eq!(swap(b, slot, 0)?, 0);
    assert_eq!(b.byte("wPartyCount")?, 2);
    assert_eq!(b.read::<3>("wPartySpecies")?[2], 255);
    assert_eq!(b.word("wPartyMon1HP")?, 140);
    let pointer = b.call_with("GetStorageBoxPointer", &[(BC, slot)])?;
    assert_eq!(pointer.e, 0);
    Ok(())
}
fn round_trip(record: Record, box_number: u8, slot: u8) -> Result<()> {
    let mut b = empty_boxes()?;
    party(&mut b, record)?;
    let cell = pair(box_number, slot);
    deposit(&mut b, cell)?;
    withdraw(&mut b, cell)?;
    let mon = b.byte("wPartyMon2Species")?;
    assert_eq!(Pokemon.index(&mut b, mon)?, record.species.id());
    assert_eq!(
        b.read::<2>("wPartySpecies")?[1],
        if record.egg { EGG } else { mon }
    );
    let id = b.byte("wPartyMon2Item")?;
    assert_eq!(Item.index(&mut b, id)?, item_index(record.item));
    for (id, attack) in b
        .read::<4>("wPartyMon2Moves")?
        .into_iter()
        .zip(record.moves)
    {
        assert_eq!(Move.index(&mut b, id)?, attack.id());
    }
    assert_eq!(b.read::<4>("wPartyMon2PP")?.map(|v| v >> 6), record.ups);
    assert_eq!(b.read::<11>("wPartyMon2Nickname")?, NICK);
    assert_eq!(b.read::<8>("wPartyMon2OT")?, TRAINER);
    assert_eq!(b.byte("wPartyMon2Status")?, 0);
    assert_eq!(
        b.word("wPartyMon2HP")?,
        if record.egg {
            0
        } else {
            b.word("wPartyMon2MaxHP")?
        }
    );
    Ok(())
}

fn attribute(last: u8, happiness: u8, virus: u8, level: u8, field: &str) -> Result<()> {
    let mut b = empty_boxes()?;
    // Spearow can learn all four moves. Compare one PP Up on the last
    // move with no PP Ups there. The other three slots have one each.
    party(
        &mut b,
        Record {
            species: species::SPEAROW,
            moves: [moves::FLY, moves::STEEL_WING, moves::RETURN, moves::PROTECT],
            ups: [1, 1, 1, last],
            happiness,
            ..Record::default()
        },
    )?;
    b.set("wPartyMon2PokerusStatus", virus)?;
    b.set("wPartyMon2Level", level)?;
    let exp = u32::from(level).pow(3).to_be_bytes();
    b.write("wPartyMon2Exp", &exp[1..])?;
    // Morning catch, level 15, Route 10, female trainer, Poké Ball.
    if GEN == 2 {
        b.write("wPartyMon2CaughtData", &[0x4f, 0xc3])?;
    } else {
        b.write("wPartyMon2CaughtData", &[0x44, 0x8f, 0x43])?;
    }
    let party_field = format!("wPartyMon2{field}");
    let saved_field = format!("sNewBoxMons1Mon1{field}");
    let expected = b.byte(&party_field)?;
    let cell = pair(1, 1);
    deposit(&mut b, cell)?;
    assert_eq!(b.byte(&saved_field)?, expected, "box entry");
    withdraw(&mut b, cell)?;
    assert_eq!(b.byte(&party_field)?, expected, "after withdrawal");
    Ok(())
}
#[test]
fn ordinary_item_in_box_1_slot_1() -> Result<()> {
    round_trip(Record::default(), 1, 1)
}

#[test]
fn ordinary_item_in_box_15_slot_20() -> Result<()> {
    round_trip(Record::default(), 15, 20)
}

#[test]
fn berry_in_box_1_slot_1() -> Result<()> {
    round_trip(
        Record {
            item: item::BERRY,
            ..Record::default()
        },
        1,
        1,
    )
}

#[test]
fn berry_in_box_15_slot_20() -> Result<()> {
    round_trip(
        Record {
            item: item::BERRY,
            ..Record::default()
        },
        15,
        20,
    )
}

#[test]
fn poke_ball_in_box_1_slot_1() -> Result<()> {
    round_trip(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        1,
        1,
    )
}

#[test]
fn poke_ball_in_box_15_slot_20() -> Result<()> {
    round_trip(
        Record {
            item: item::POKE_BALL,
            ..Record::default()
        },
        15,
        20,
    )
}

#[test]
fn no_item_in_box_1_slot_1() -> Result<()> {
    round_trip(
        Record {
            item: item::NO_ITEM,
            ..Record::default()
        },
        1,
        1,
    )
}

#[test]
fn no_item_in_box_15_slot_20() -> Result<()> {
    round_trip(
        Record {
            item: item::NO_ITEM,
            ..Record::default()
        },
        15,
        20,
    )
}

#[test]
fn egg_in_box_1_slot_1() -> Result<()> {
    round_trip(
        Record {
            egg: true,
            ..Record::default()
        },
        1,
        1,
    )
}

#[test]
fn egg_in_box_15_slot_20() -> Result<()> {
    round_trip(
        Record {
            egg: true,
            ..Record::default()
        },
        15,
        20,
    )
}

#[test]
fn friendship_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x12, 65, "Happiness")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x12, 65, "Happiness")
}

#[test]
fn pokerus_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x12, 65, "PokerusStatus")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn pokerus_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x12, 65, "PokerusStatus")
}

#[test]
fn infection_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 65, "PokerusStatus")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn infection_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 65, "PokerusStatus")
}

#[test]
fn time_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 65, "CaughtData")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn time_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 65, "CaughtData")
}

#[test]
fn location_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 65, "CaughtLocation")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn location_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 65, "CaughtLocation")
}

#[test]
fn level_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 65, "Level")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn level_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 65, "Level")
}

#[test]
fn level_after_strain_one_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x12, 65, "Level")
}

#[test]
fn level_after_strain_one_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x12, 65, "Level")
}

#[test]
fn level_after_low_friendship_with_three_boosted_moves() -> Result<()> {
    attribute(0, 63, 0x41, 65, "Level")
}

#[test]
fn level_after_low_friendship_with_four_boosted_moves() -> Result<()> {
    attribute(1, 63, 0x41, 65, "Level")
}

gen3_only! {
    #[test]
    fn combusken_with_berry_and_swallow() -> Result<()> {
        round_trip(
            Record {
                species: species::COMBUSKEN,
                item: item::BERRY,
                moves: [
                    moves::SWALLOW,
                    moves::HEAT_WAVE,
                    moves::WATER_PULSE,
                    moves::PSYCHO_BOOST,
                ],
                ..Record::default()
            },
            15,
            20,
        )
    }
    #[test]
    fn blaziken_with_aliased_moves() -> Result<()> {
        round_trip(
            Record {
                species: species::BLAZIKEN,
                item: item::BERRY,
                moves: [
                    moves::POUND,
                    moves::HEAT_WAVE,
                    moves::PSYCHIC_M,
                    moves::WATER_PULSE,
                ],
                ..Record::default()
            },
            1,
            1,
        )
    }
}
#[test]
fn level_50_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 50, "Level")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn level_50_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 50, "Level")
}

#[test]
fn level_64_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 64, "Level")
}

#[test]
fn level_64_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 64, "Level")
}

#[test]
fn level_100_with_three_boosted_moves() -> Result<()> {
    attribute(0, 220, 0x41, 100, "Level")
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn level_100_with_four_boosted_moves() -> Result<()> {
    attribute(1, 220, 0x41, 100, "Level")
}

gen3_only! {
    #[test]
    fn caught_level_with_three_boosted_moves() -> Result<()> {
        attribute(0, 220, 0x41, 65, "CaughtLevel")
    }

    #[test]
    #[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
    fn caught_level_with_four_boosted_moves() -> Result<()> {
        attribute(1, 220, 0x41, 65, "CaughtLevel")
    }
}
