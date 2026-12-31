use super::*;

fn full() -> [Mon; 6] {
    [RAICHU, ABRA, MEOWTH, PSYDUCK, EEVEE, PIKACHU].map(|species| mon(species, [TACKLE]))
}

fn slot(side: Side, index: u8, accept: bool) -> Result<()> {
    let mut t = begin(side, full(), [mon(SQUIRTLE, [BUBBLE]), mon(MARILL, [SURF])])?;
    mirrored(&t)?;
    let mut local = (1..=6)
        .map(|n| t.party(side, Player, n))
        .collect::<Result<Vec<_>>>()?;
    let mut remote = vec![t.party(side, Opponent, 1)?, t.party(side, Opponent, 2)?];
    let decision = if accept { Accept } else { Cancel };
    let r = choose(&mut t, side, Offer(index, decision), Offer(1, Accept))?;
    assert_eq!(r.completed, accept);
    if accept {
        confirmed(&r, side, index, 1, 0);
        let chosen = local.remove(usize::from(index) - 1);
        local.push(remote.remove(0));
        remote.push(chosen);
    } else {
        wire(&r, side, &[(index - 1, 0), (1, 2)]);
    }
    assert_eq!(t.count(side, Player)?, 6);
    assert_eq!(t.count(side.other(), Player)?, 2);
    for (i, expected) in local.into_iter().enumerate() {
        assert_eq!(t.party(side, Player, i as u8 + 1)?, expected);
    }
    for (i, expected) in remote.into_iter().enumerate() {
        assert_eq!(t.party(side.other(), Player, i as u8 + 1)?, expected);
    }
    mirrored(&t)
}
both_sides!(
    the_first_member_moves_to_the_end_of_a_short_party,
    slot(1, true)
);
both_sides!(
    a_middle_offer_preserves_the_order_of_the_survivors,
    slot(3, true)
);
both_sides!(the_last_slot_goes_to_the_shorter_party, slot(6, true));
both_sides!(
    canceling_a_middle_offer_keeps_the_original_order,
    slot(3, false)
);

#[test]
fn a_full_party_on_both_sides_can_trade_different_slots() -> Result<()> {
    let mut t = teams()?.trade_center()?;
    mirrored(&t)?;
    let a = t.party(Player, Player, 5)?;
    let b = t.party(Opponent, Player, 2)?;
    let r = t.trade(5, 2)?;
    confirmed(&r, Player, 5, 2, 0);
    assert_eq!(t.party(Player, Player, 6)?, b);
    assert_eq!(t.party(Opponent, Player, 6)?, a);
    assert_eq!(t.party(Player, Player, 5)?.species, MEW);
    assert_eq!(t.party(Opponent, Player, 5)?.species, ABRA);
    mirrored(&t)
}

fn invalid(side: Side, slot: u8) -> Result<()> {
    let mut t = trade_pair()?;
    let start = t.emulator(side).elapsed_dots();
    assert!(choose(&mut t, side, Offer(slot, Accept), Offer(1, Accept)).is_err());
    assert_eq!(t.emulator(side).elapsed_dots(), start);
    confirmed(&t.trade(1, 1)?, side, 1, 1, 0);
    mirrored(&t)
}
both_sides!(slot_zero_leaves_the_next_offer_available, invalid(0));
both_sides!(an_empty_slot_leaves_the_next_offer_available, invalid(2));
both_sides!(a_seventh_slot_is_never_available, invalid(7));

gen3_only! {
    fn extended(side:Side)->Result<()>{
        let mut party=full();
        party[5]=mon(BLAZIKEN,[HEAT_WAVE,SWALLOW,UPROAR,HAIL]).item(item::MINT_BERRY);
        let mut t=begin(side,party,full())?;
        let expected=t.party(side,Player,6)?;
        let r=t.trade(6,6)?;
        confirmed(&r,side,6,6,0);
        assert_eq!(t.party(side.other(),Player,6)?,expected);
        assert_eq!(t.party(side,Player,6)?.species,PIKACHU);
        mirrored(&t)
    }
    both_sides!(slot_six_receives_extended_species_and_moves,extended());
}
