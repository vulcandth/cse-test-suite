use super::*;

fn pair(stops: &[u8]) -> Result<()> {
    let mut b = Battle::new(
        [candidate(TOTODILE, 18), candidate(CHIKORITA, 16)],
        target(),
    )?;
    b.turn(switch(2), SPLASH)?;
    knockout(&mut b)?;
    for &slot in stops {
        b.cancel_evolution(slot);
    }
    let end = b.finish()?;
    let slots = end.attempts.iter().map(|e| e.slot).collect::<Vec<_>>();
    assert_eq!(slots, [1, 2]);
    check(
        &b,
        1,
        if stops.contains(&1) {
            TOTODILE
        } else {
            CROCONAW
        },
    )?;
    check(
        &b,
        2,
        if stops.contains(&2) {
            CHIKORITA
        } else {
            BAYLEEF
        },
    )
}
#[test]
fn two_evolutions_in_party_order() -> Result<()> {
    pair(&[])
}
#[test]
fn stop_only_the_first() -> Result<()> {
    pair(&[1])
}
#[test]
fn stop_only_the_second() -> Result<()> {
    pair(&[2])
}
#[test]
fn stop_both() -> Result<()> {
    pair(&[1, 2])
}

fn bench(slot: u8, share: bool, fit: bool) -> Result<()> {
    let mut party = vec![mon(MEW, [DRAGON_RAGE]); 6];
    let mut reserve = candidate(BULBASAUR, 16);
    if share {
        reserve = reserve.item(item::EXP_SHARE);
    }
    if !fit {
        reserve = reserve.hp(0);
    }
    party[usize::from(slot - 1)] = reserve;
    let mut b = Battle::new(party, target())?;
    knockout(&mut b)?;
    let lead = b.party(Player, 1)?;
    let end = b.finish()?;
    assert_eq!(b.party(Player, 1)?, lead);
    assert_eq!(
        end.attempts.iter().map(|e| e.slot).collect::<Vec<_>>(),
        if share && fit { vec![slot] } else { vec![] }
    );
    check(&b, slot, if share && fit { IVYSAUR } else { BULBASAUR })?;
    assert_eq!(
        b.party(Player, slot)?.item,
        if share {
            item::EXP_SHARE
        } else {
            item::NO_ITEM
        }
    );
    Ok(())
}

#[test]
fn holder_in_slot_2() -> Result<()> {
    bench(2, true, true)
}

#[test]
fn fainted_holder_in_slot_2() -> Result<()> {
    bench(2, true, false)
}

#[test]
fn nonholder_in_slot_2() -> Result<()> {
    bench(2, false, true)
}

#[test]
fn holder_in_slot_3() -> Result<()> {
    bench(3, true, true)
}

#[test]
fn fainted_holder_in_slot_3() -> Result<()> {
    bench(3, true, false)
}

#[test]
fn nonholder_in_slot_3() -> Result<()> {
    bench(3, false, true)
}

#[test]
fn holder_in_slot_4() -> Result<()> {
    bench(4, true, true)
}

#[test]
fn fainted_holder_in_slot_4() -> Result<()> {
    bench(4, true, false)
}

#[test]
fn nonholder_in_slot_4() -> Result<()> {
    bench(4, false, true)
}

#[test]
fn holder_in_slot_5() -> Result<()> {
    bench(5, true, true)
}

#[test]
fn fainted_holder_in_slot_5() -> Result<()> {
    bench(5, true, false)
}

#[test]
fn nonholder_in_slot_5() -> Result<()> {
    bench(5, false, true)
}

#[test]
fn holder_in_slot_6() -> Result<()> {
    bench(6, true, true)
}

#[test]
fn fainted_holder_in_slot_6() -> Result<()> {
    bench(6, true, false)
}

#[test]
fn nonholder_in_slot_6() -> Result<()> {
    bench(6, false, true)
}

#[test]
fn all_six_can_evolve_from_one_knockout() -> Result<()> {
    let mut b = Battle::new(vec![candidate(BULBASAUR, 16); 6], target())?;
    for i in 2..=6 {
        b.turn(switch(i), SPLASH)?;
    }
    knockout(&mut b)?;
    let end = b.finish()?;
    assert_eq!(
        end.attempts.iter().map(|v| v.slot).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6]
    );
    for i in 1..=6 {
        check(&b, i, IVYSAUR)?;
    }
    Ok(())
}
#[test]
fn a_large_award_does_not_evolve_twice() -> Result<()> {
    let mut b = Battle::new(
        candidate(CATERPIE, 7),
        mon(BLISSEY, [SPLASH]).level(50).hp(1),
    )?;
    knockout(&mut b)?;
    assert!(b.party(Player, 1)?.level >= 10);
    let end = b.finish()?;
    assert_eq!(end.attempts.len(), 1);
    check(&b, 1, METAPOD)
}
