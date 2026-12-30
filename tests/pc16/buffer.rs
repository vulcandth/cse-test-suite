use super::{storage::*, *};

fn encoded(record: Record) -> Result<()> {
    let mut b = machine()?;
    record.prepare(&mut b)?;
    b.call("EncodeBufferMon")?;
    let word = |field: &str| -> Result<u16> {
        let low = b.byte(&format!("wEncodedBufferMon{field}Low"))?;
        let high = b.byte(&format!("wEncodedBufferMon{field}High"))?;
        Ok(u16::from_le_bytes([low, high]))
    };
    assert_eq!(word("Species")?, record.species.id());
    assert_eq!(word("Item")?, item_index(record.item));
    let low = b.read::<4>("wEncodedBufferMonMovesLow")?;
    let high = b.read::<4>("wEncodedBufferMonMovesHigh")?;
    assert_eq!(high.map(|byte| byte >> 6), record.ups);
    for (i, movement) in record.moves.into_iter().enumerate() {
        assert_eq!(u16::from_le_bytes([low[i], high[i] & 63]), movement.id());
    }
    assert_eq!(b.byte("wEncodedBufferMonHappiness")?, record.happiness);
    Ok(())
}

fn decoded(record: Record) -> Result<()> {
    let mut b = record.decode()?;
    record.check_indexes(&mut b)?;
    record.check_pp(&b)?;
    assert_eq!(b.word("wBufferMonID")?, 0x2b14);
    assert_eq!(b.read::<3>("wBufferMonExp")?, [1, 0xe8, 0x48]);
    assert_eq!(b.read::<11>("wBufferMonNickname")?, NICK);
    assert_eq!(b.read::<8>("wBufferMonOT")?, TRAINER);
    assert_eq!(b.byte("wBufferMonHappiness")?, record.happiness);
    assert_eq!(b.byte("wBufferMonPokerusStatus")?, 0x12);
    assert_eq!(b.byte("wBufferMonLevel")?, 50);
    assert_eq!(b.byte("wBufferMonStatus")?, 0);
    let max = b.word("wBufferMonMaxHP")?;
    assert!(max > 1);
    assert_eq!(b.word("wBufferMonHP")?, if record.egg { 0 } else { max });
    Ok(())
}

fn persistent(ups: [u8; 4], happiness: u8, field: &str, expected: u8) -> Result<()> {
    let record = Record {
        ups,
        happiness,
        ..Record::default()
    };
    let b = record.decode()?;
    record.check_pp(&b)?;
    assert_eq!(b.byte(field)?, expected);
    Ok(())
}
#[test]
fn encoded_four_moves() -> Result<()> {
    encoded(Record::default())
}

#[test]
fn decoded_four_moves() -> Result<()> {
    decoded(Record::default())
}

#[test]
fn encoded_no_item() -> Result<()> {
    encoded(Record {
        item: item::NO_ITEM,
        ..Record::default()
    })
}

#[test]
fn decoded_no_item() -> Result<()> {
    decoded(Record {
        item: item::NO_ITEM,
        ..Record::default()
    })
}

#[test]
fn encoded_berry() -> Result<()> {
    encoded(Record {
        item: item::BERRY,
        ..Record::default()
    })
}

#[test]
fn decoded_berry() -> Result<()> {
    decoded(Record {
        item: item::BERRY,
        ..Record::default()
    })
}

#[test]
fn encoded_poke_ball() -> Result<()> {
    encoded(Record {
        item: item::POKE_BALL,
        ..Record::default()
    })
}

#[test]
fn decoded_poke_ball() -> Result<()> {
    decoded(Record {
        item: item::POKE_BALL,
        ..Record::default()
    })
}

#[test]
fn encoded_egg() -> Result<()> {
    encoded(Record {
        egg: true,
        ..Record::default()
    })
}

#[test]
fn decoded_egg() -> Result<()> {
    decoded(Record {
        egg: true,
        ..Record::default()
    })
}

#[test]
fn encoded_one_move() -> Result<()> {
    encoded(Record {
        moves: [moves::POUND, moves::NO_MOVE, moves::NO_MOVE, moves::NO_MOVE],
        ups: [2, 0, 0, 0],
        ..Record::default()
    })
}

#[test]
fn decoded_one_move() -> Result<()> {
    decoded(Record {
        moves: [moves::POUND, moves::NO_MOVE, moves::NO_MOVE, moves::NO_MOVE],
        ups: [2, 0, 0, 0],
        ..Record::default()
    })
}

#[test]
fn encoded_celebi() -> Result<()> {
    encoded(Record {
        species: species::CELEBI,
        ..Record::default()
    })
}

#[test]
fn decoded_celebi() -> Result<()> {
    decoded(Record {
        species: species::CELEBI,
        ..Record::default()
    })
}

#[test]
fn slot_1_with_1_pp_up() -> Result<()> {
    decoded(Record {
        ups: [1, 0, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_2_with_1_pp_up() -> Result<()> {
    decoded(Record {
        ups: [0, 1, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_3_with_1_pp_up() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 1, 0],
        ..Record::default()
    })
}

#[test]
fn slot_4_with_1_pp_up() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 0, 1],
        ..Record::default()
    })
}

#[test]
fn slot_1_with_2_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [2, 0, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_2_with_2_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 2, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_3_with_2_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 2, 0],
        ..Record::default()
    })
}

#[test]
fn slot_4_with_2_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 0, 2],
        ..Record::default()
    })
}

#[test]
fn slot_1_with_3_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [3, 0, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_2_with_3_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 3, 0, 0],
        ..Record::default()
    })
}

#[test]
fn slot_3_with_3_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 3, 0],
        ..Record::default()
    })
}

#[test]
fn slot_4_with_3_pp_ups() -> Result<()> {
    decoded(Record {
        ups: [0, 0, 0, 3],
        ..Record::default()
    })
}

#[test]
fn friendship_0_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 0, "wBufferMonHappiness", 0)
}

#[test]
fn friendship_0_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 0, "wBufferMonHappiness", 0)
}

#[test]
fn friendship_1_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 1, "wBufferMonHappiness", 1)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_1_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 1, "wBufferMonHappiness", 1)
}

#[test]
fn friendship_63_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 63, "wBufferMonHappiness", 63)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_63_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 63, "wBufferMonHappiness", 63)
}

#[test]
fn friendship_64_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 64, "wBufferMonHappiness", 64)
}

#[test]
fn friendship_64_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 64, "wBufferMonHappiness", 64)
}

#[test]
fn friendship_70_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 70, "wBufferMonHappiness", 70)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_70_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 70, "wBufferMonHappiness", 70)
}

#[test]
fn friendship_173_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 173, "wBufferMonHappiness", 173)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_173_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 173, "wBufferMonHappiness", 173)
}

#[test]
fn friendship_192_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 192, "wBufferMonHappiness", 192)
}

#[test]
fn friendship_192_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 192, "wBufferMonHappiness", 192)
}

#[test]
fn friendship_255_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 255, "wBufferMonHappiness", 255)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn friendship_255_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 255, "wBufferMonHappiness", 255)
}

#[test]
fn pokerus_after_friendship_63_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 63, "wBufferMonPokerusStatus", 0x12)
}

#[test]
fn pokerus_after_friendship_63_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 63, "wBufferMonPokerusStatus", 0x12)
}

#[test]
fn pokerus_after_friendship_64_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 64, "wBufferMonPokerusStatus", 0x12)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn pokerus_after_friendship_64_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 64, "wBufferMonPokerusStatus", 0x12)
}

#[test]
fn pokerus_after_friendship_70_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 70, "wBufferMonPokerusStatus", 0x12)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn pokerus_after_friendship_70_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 70, "wBufferMonPokerusStatus", 0x12)
}

#[test]
fn pokerus_after_friendship_255_with_three_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 0], 255, "wBufferMonPokerusStatus", 0x12)
}

#[test]
#[ignore = "Decoding PP Ups overwrites adjacent fields. See docs/regressions.md."]
fn pokerus_after_friendship_255_with_four_boosted_moves() -> Result<()> {
    persistent([1, 1, 1, 1], 255, "wBufferMonPokerusStatus", 0x12)
}

gen3_only! {
    #[test]
    fn encoded_last_one_byte_species() -> Result<()> {
        encoded(Record {
            species: species::TORCHIC,
            ..Record::default()
        })
    }

    #[test]
    fn decoded_last_one_byte_species() -> Result<()> {
        decoded(Record {
            species: species::TORCHIC,
            ..Record::default()
        })
    }

    #[test]
    fn encoded_species_256() -> Result<()> {
        encoded(Record {
            species: species::COMBUSKEN,
            ..Record::default()
        })
    }

    #[test]
    fn decoded_species_256() -> Result<()> {
        decoded(Record {
            species: species::COMBUSKEN,
            ..Record::default()
        })
    }

    #[test]
    fn encoded_species_257() -> Result<()> {
        encoded(Record {
            species: species::BLAZIKEN,
            ..Record::default()
        })
    }

    #[test]
    fn decoded_species_257() -> Result<()> {
        decoded(Record {
            species: species::BLAZIKEN,
            ..Record::default()
        })
    }

    #[test]
    fn encoded_last_species() -> Result<()> {
        encoded(Record {
            species: species::DEOXYS,
            ..Record::default()
        })
    }

    #[test]
    fn decoded_last_species() -> Result<()> {
        decoded(Record {
            species: species::DEOXYS,
            ..Record::default()
        })
    }

    #[test]
    fn encoded_same_low_byte_moves() -> Result<()> {
        encoded(Record {
            moves: [
                moves::POUND,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHIC_M,
            ],
            ..Record::default()
        })
    }

    #[test]
    fn decoded_same_low_byte_moves() -> Result<()> {
        decoded(Record {
            moves: [
                moves::POUND,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHIC_M,
            ],
            ..Record::default()
        })
    }

    #[test]
    fn encoded_four_extended_moves() -> Result<()> {
        encoded(Record {
            moves: [
                moves::SWALLOW,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHO_BOOST,
            ],
            ..Record::default()
        })
    }

    #[test]
    fn decoded_four_extended_moves() -> Result<()> {
        decoded(Record {
            moves: [
                moves::SWALLOW,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHO_BOOST,
            ],
            ..Record::default()
        })
    }

    #[test]
    fn encoded_all_extensions() -> Result<()> {
        encoded(Record {
            species: species::COMBUSKEN,
            item: item::BERRY,
            moves: [
                moves::SWALLOW,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHO_BOOST,
            ],
            ..Record::default()
        })
    }

    #[test]
    fn decoded_all_extensions() -> Result<()> {
        decoded(Record {
            species: species::COMBUSKEN,
            item: item::BERRY,
            moves: [
                moves::SWALLOW,
                moves::HEAT_WAVE,
                moves::WATER_PULSE,
                moves::PSYCHO_BOOST,
            ],
            ..Record::default()
        })
    }
}
