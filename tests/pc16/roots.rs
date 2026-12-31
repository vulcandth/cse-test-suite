//! An entry held by a single live structure must outlast the recent-ID ring.
//! Removing only that reference makes the same slot collectible.
use super::*;

fn reference(table: Table, label: &str, slot: usize) -> Result<()> {
    let mut b = machine()?;
    let index = match table {
        Pokemon => 151,
        Move => 33,
        Item => item_index(item::LEFTOVERS),
    };
    let id = table.id(&mut b, index)?;
    table.allocate(&mut b, 0x600, table.recent())?;
    let mut record = vec![0; slot + 1];
    record[slot] = id;
    b.write(label, &record)?;
    collect(&mut b)?;
    assert_eq!(table.entry(&b, id)?, index, "{label}[{slot}] was live");
    record[slot] = 0;
    b.write(label, &record)?;
    collect(&mut b)?;
    assert_eq!(table.entry(&b, id)?, 0, "{label}[{slot}] was released");
    Ok(())
}

mod species {
    use super::*;
    #[test]
    fn party_lead() -> Result<()> {
        reference(Pokemon, "wPartyMon1Species", 0)
    }

    #[test]
    fn party_sixth() -> Result<()> {
        reference(Pokemon, "wPartyMon6Species", 0)
    }

    #[test]
    fn trainer_lead() -> Result<()> {
        reference(Pokemon, "wOTPartyMon1Species", 0)
    }

    #[test]
    fn trainer_sixth() -> Result<()> {
        reference(Pokemon, "wOTPartyMon6Species", 0)
    }

    #[test]
    fn day_care_man() -> Result<()> {
        reference(Pokemon, "wBreedMon1Species", 0)
    }

    #[test]
    fn day_care_lady() -> Result<()> {
        reference(Pokemon, "wBreedMon2Species", 0)
    }

    #[test]
    fn pc_buffer() -> Result<()> {
        reference(Pokemon, "wBufferMonSpecies", 0)
    }

    #[test]
    fn summary() -> Result<()> {
        reference(Pokemon, "wTempMonSpecies", 0)
    }

    #[test]
    fn contest() -> Result<()> {
        reference(Pokemon, "wContestMonSpecies", 0)
    }

    #[test]
    fn player() -> Result<()> {
        reference(Pokemon, "wBattleMonSpecies", 0)
    }

    #[test]
    fn opponent() -> Result<()> {
        reference(Pokemon, "wEnemyMonSpecies", 0)
    }

    #[test]
    fn egg() -> Result<()> {
        reference(Pokemon, "wEggMonSpecies", 0)
    }

    #[test]
    fn first_roamer() -> Result<()> {
        reference(Pokemon, "wRoamMon1", 0)
    }

    #[test]
    fn third_roamer() -> Result<()> {
        reference(Pokemon, "wRoamMon3", 0)
    }

    #[test]
    fn contest_winner() -> Result<()> {
        reference(Pokemon, "wBugContestFirstPlaceMon", 0)
    }

    #[test]
    fn contest_third() -> Result<()> {
        reference(Pokemon, "wBugContestThirdPlaceMon", 0)
    }

    #[test]
    fn odd_egg() -> Result<()> {
        reference(Pokemon, "wOddEggSpecies", 0)
    }

    #[test]
    fn base_stats() -> Result<()> {
        reference(Pokemon, "wBaseSpecies", 0)
    }
}

mod moves {
    use super::*;
    #[test]
    fn party_lead_first() -> Result<()> {
        reference(Move, "wPartyMon1Moves", 0)
    }

    #[test]
    fn party_lead_fourth() -> Result<()> {
        reference(Move, "wPartyMon1Moves", 3)
    }

    #[test]
    fn party_sixth_first() -> Result<()> {
        reference(Move, "wPartyMon6Moves", 0)
    }

    #[test]
    fn party_sixth_fourth() -> Result<()> {
        reference(Move, "wPartyMon6Moves", 3)
    }

    #[test]
    fn trainer_lead_first() -> Result<()> {
        reference(Move, "wOTPartyMon1Moves", 0)
    }

    #[test]
    fn trainer_lead_fourth() -> Result<()> {
        reference(Move, "wOTPartyMon1Moves", 3)
    }

    #[test]
    fn trainer_sixth_first() -> Result<()> {
        reference(Move, "wOTPartyMon6Moves", 0)
    }

    #[test]
    fn trainer_sixth_fourth() -> Result<()> {
        reference(Move, "wOTPartyMon6Moves", 3)
    }

    #[test]
    fn day_care_man_first() -> Result<()> {
        reference(Move, "wBreedMon1Moves", 0)
    }

    #[test]
    fn day_care_man_fourth() -> Result<()> {
        reference(Move, "wBreedMon1Moves", 3)
    }

    #[test]
    fn day_care_lady_first() -> Result<()> {
        reference(Move, "wBreedMon2Moves", 0)
    }

    #[test]
    fn day_care_lady_fourth() -> Result<()> {
        reference(Move, "wBreedMon2Moves", 3)
    }

    #[test]
    fn pc_buffer_first() -> Result<()> {
        reference(Move, "wBufferMonMoves", 0)
    }

    #[test]
    fn pc_buffer_fourth() -> Result<()> {
        reference(Move, "wBufferMonMoves", 3)
    }

    #[test]
    fn summary_first() -> Result<()> {
        reference(Move, "wTempMonMoves", 0)
    }

    #[test]
    fn summary_fourth() -> Result<()> {
        reference(Move, "wTempMonMoves", 3)
    }

    #[test]
    fn contest_first() -> Result<()> {
        reference(Move, "wContestMonMoves", 0)
    }

    #[test]
    fn contest_fourth() -> Result<()> {
        reference(Move, "wContestMonMoves", 3)
    }

    #[test]
    fn player_first() -> Result<()> {
        reference(Move, "wBattleMonMoves", 0)
    }

    #[test]
    fn player_fourth() -> Result<()> {
        reference(Move, "wBattleMonMoves", 3)
    }

    #[test]
    fn opponent_first() -> Result<()> {
        reference(Move, "wEnemyMonMoves", 0)
    }

    #[test]
    fn opponent_fourth() -> Result<()> {
        reference(Move, "wEnemyMonMoves", 3)
    }

    #[test]
    fn egg_first() -> Result<()> {
        reference(Move, "wEggMonMoves", 0)
    }

    #[test]
    fn egg_fourth() -> Result<()> {
        reference(Move, "wEggMonMoves", 3)
    }

    #[test]
    fn wild_first() -> Result<()> {
        reference(Move, "wWildMonMoves", 0)
    }

    #[test]
    fn wild_fourth() -> Result<()> {
        reference(Move, "wWildMonMoves", 3)
    }

    #[test]
    fn used_first() -> Result<()> {
        reference(Move, "wPlayerUsedMoves", 0)
    }

    #[test]
    fn used_fourth() -> Result<()> {
        reference(Move, "wPlayerUsedMoves", 3)
    }

    #[test]
    fn name() -> Result<()> {
        reference(Move, "wNamedObjectIndex", 0)
    }

    #[test]
    fn tm() -> Result<()> {
        reference(Move, "wPutativeTMHMMove", 0)
    }

    #[test]
    fn player_selected() -> Result<()> {
        reference(Move, "wCurPlayerMove", 0)
    }

    #[test]
    fn player_disabled() -> Result<()> {
        reference(Move, "wDisabledMove", 0)
    }

    #[test]
    fn player_previous() -> Result<()> {
        reference(Move, "wLastPlayerMove", 0)
    }

    gen3_only! {
        #[test]
        fn player_printed() -> Result<()> {
            reference(Move, "wLastPlayerPrintedMove", 0)
        }

        #[test]
        fn opponent_printed() -> Result<()> {
            reference(Move, "wLastEnemyPrintedMove", 0)
        }

        #[test]
        fn player_last_taken() -> Result<()> {
            reference(Move, "wPlayerLastTakenMove", 0)
        }

        #[test]
        fn opponent_last_taken() -> Result<()> {
            reference(Move, "wEnemyLastTakenMove", 0)
        }

        #[test]
        fn player_delayed_attack() -> Result<()> {
            reference(Move, "wPlayerFutureSightMove", 0)
        }

        #[test]
        fn opponent_delayed_attack() -> Result<()> {
            reference(Move, "wEnemyFutureSightMove", 0)
        }
    }

    #[test]
    fn player_counter() -> Result<()> {
        reference(Move, "wLastPlayerCounterMove", 0)
    }

    #[test]
    fn player_binding() -> Result<()> {
        reference(Move, "wPlayerTrappingMove", 0)
    }

    #[test]
    fn player_animation() -> Result<()> {
        reference(Move, "wPlayerMoveStructAnimation", 0)
    }

    #[test]
    fn opponent_selected() -> Result<()> {
        reference(Move, "wCurEnemyMove", 0)
    }

    #[test]
    fn opponent_disabled() -> Result<()> {
        reference(Move, "wEnemyDisabledMove", 0)
    }

    #[test]
    fn opponent_previous() -> Result<()> {
        reference(Move, "wLastEnemyMove", 0)
    }

    #[test]
    fn opponent_counter() -> Result<()> {
        reference(Move, "wLastEnemyCounterMove", 0)
    }

    #[test]
    fn opponent_binding() -> Result<()> {
        reference(Move, "wEnemyTrappingMove", 0)
    }

    #[test]
    fn opponent_animation() -> Result<()> {
        reference(Move, "wEnemyMoveStructAnimation", 0)
    }
}

mod items {
    use super::*;
    #[test]
    fn party_lead() -> Result<()> {
        reference(Item, "wPartyMon1Item", 0)
    }

    #[test]
    fn party_sixth() -> Result<()> {
        reference(Item, "wPartyMon6Item", 0)
    }

    #[test]
    fn trainer_lead() -> Result<()> {
        reference(Item, "wOTPartyMon1Item", 0)
    }

    #[test]
    fn trainer_sixth() -> Result<()> {
        reference(Item, "wOTPartyMon6Item", 0)
    }

    #[test]
    fn day_care_man() -> Result<()> {
        reference(Item, "wBreedMon1Item", 0)
    }

    #[test]
    fn day_care_lady() -> Result<()> {
        reference(Item, "wBreedMon2Item", 0)
    }

    #[test]
    fn pc_buffer() -> Result<()> {
        reference(Item, "wBufferMonItem", 0)
    }

    #[test]
    fn summary() -> Result<()> {
        reference(Item, "wTempMonItem", 0)
    }

    #[test]
    fn contest() -> Result<()> {
        reference(Item, "wContestMonItem", 0)
    }

    #[test]
    fn player() -> Result<()> {
        reference(Item, "wBattleMonItem", 0)
    }

    #[test]
    fn opponent() -> Result<()> {
        reference(Item, "wEnemyMonItem", 0)
    }

    gen3_only! {
        #[test]
        fn wild_knocked_off_item() -> Result<()> {
            reference(Item, "wWildKnockedOffItem", 0)
        }

        #[test]
        fn player_consumed_item() -> Result<()> {
            reference(Item, "wPlayerUsedItem", 0)
        }

        #[test]
        fn opponent_consumed_item() -> Result<()> {
            reference(Item, "wEnemyUsedItem", 0)
        }
    }

    #[test]
    fn switch() -> Result<()> {
        reference(Item, "wSwitchItem", 0)
    }

    #[test]
    fn pack() -> Result<()> {
        reference(Item, "wPackUsedItem", 0)
    }

    #[test]
    fn shop() -> Result<()> {
        reference(Item, "wMartItemID", 0)
    }

    #[test]
    fn current() -> Result<()> {
        reference(Item, "wCurItem", 0)
    }

    #[test]
    fn mom() -> Result<()> {
        reference(Item, "wWhichMomItem", 0)
    }

    #[test]
    fn overworld_ball() -> Result<()> {
        reference(Item, "wItemBallItemID", 0)
    }

    #[test]
    fn animation() -> Result<()> {
        reference(Item, "wBattleAnimParam", 0)
    }

    #[test]
    fn script() -> Result<()> {
        reference(Item, "wScriptVar", 0)
    }

    #[test]
    fn opponent_selection() -> Result<()> {
        reference(Item, "wCurEnemyItem", 0)
    }

    #[test]
    fn trainer_first() -> Result<()> {
        reference(Item, "wEnemyTrainerItem1", 0)
    }

    #[test]
    fn trainer_second() -> Result<()> {
        reference(Item, "wEnemyTrainerItem2", 0)
    }

    #[test]
    fn name() -> Result<()> {
        reference(Item, "wNamedObjectIndex", 0)
    }

    #[test]
    fn first_wild() -> Result<()> {
        reference(Item, "wBaseItem1", 0)
    }

    #[test]
    fn second_wild() -> Result<()> {
        reference(Item, "wBaseItem2", 0)
    }

    #[test]
    fn registered() -> Result<()> {
        reference(Item, "wRegisteredItem", 0)
    }

    #[test]
    fn kurt_first() -> Result<()> {
        reference(Item, "wKurtApricornItems", 0)
    }

    #[test]
    fn kurt_last() -> Result<()> {
        reference(Item, "wKurtApricornItems", 9)
    }
}
