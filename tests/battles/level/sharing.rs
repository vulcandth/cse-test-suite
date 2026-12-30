use super::*;

// Use three-byte experience differences. A second payment can be
// announced separately on Core, and participants need not finish the KO.
fn awards(
    team: Vec<Mon>,
    count: u8,
    foe: Species,
    level: u8,
    wild: bool,
    expected: &[u32],
) -> Result<()> {
    let enemy = mon(foe, [SPLASH]).level(level).hp(1);
    let builder = Battle::builder(team, enemy);
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    let snapshot = |b: &Battle| -> Result<Vec<u32>> {
        (1..=expected.len() as u8)
            .map(|n| b.experience(Player, n))
            .collect()
    };
    let before = snapshot(&b)?;
    for n in 2..=count {
        b.turn(switch(n), SPLASH)?;
    }
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    let gain = snapshot(&b)?
        .iter()
        .zip(before)
        .map(|(after, start)| after - start)
        .collect::<Vec<_>>();
    assert_eq!(gain, expected);
    Ok(())
}
fn member() -> Mon {
    mon(MEW, [DRAGON_RAGE])
}

fn divide(count: u8, foe: Species, level: u8, wild: bool, core: u32, gen3: u32) -> Result<()> {
    let expected = if crate::GEN == 2 { core } else { gen3 };
    awards(
        vec![member(); usize::from(count)],
        count,
        foe,
        level,
        wild,
        &vec![expected; usize::from(count)],
    )
}

fn roles(active: bool, reserve: bool, second: bool, wild: bool, expected: [u32; 3]) -> Result<()> {
    let held = |yes| {
        if yes {
            member().item(item::EXP_SHARE)
        } else {
            member()
        }
    };
    awards(
        vec![held(active), held(reserve), held(second)],
        1,
        MAGIKARP,
        5,
        wild,
        &expected,
    )
}

fn bench(hp: u16, egg_slot: bool, held: bool) -> Result<()> {
    let item = if held { item::EXP_SHARE } else { item::NO_ITEM };
    let other = if egg_slot {
        egg(TOGEPI, [GROWL])
    } else {
        member().hp(hp)
    }
    .item(item);
    let split = held && hp > 0 && !egg_slot;
    awards(
        vec![member(), other],
        1,
        MAGIKARP,
        5,
        true,
        if split { &[7, 7] } else { &[14, 0] },
    )
}
fn bonus(active: Item, reserve: Item, award: [u32; 2]) -> Result<()> {
    awards(
        vec![member().item(active), member().item(reserve)],
        1,
        MAGIKARP,
        5,
        false,
        &award,
    )
}
#[test]
fn wild_caterpie_with_1_participant() -> Result<()> {
    divide(1, CATERPIE, 14, true, 106, 106)
}

#[test]
fn trainer_caterpie_with_1_participant() -> Result<()> {
    divide(1, CATERPIE, 14, false, 159, 159)
}

#[test]
fn wild_magikarp_with_1_participant() -> Result<()> {
    divide(1, MAGIKARP, 21, true, 60, 60)
}

#[test]
fn trainer_magikarp_with_1_participant() -> Result<()> {
    divide(1, MAGIKARP, 21, false, 90, 90)
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_caterpie_with_2_participants() -> Result<()> {
        divide(2, CATERPIE, 14, true, 52, 53)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_caterpie_with_2_participants() -> Result<()> {
        divide(2, CATERPIE, 14, false, 78, 79)
    }
}

#[test]
fn wild_magikarp_with_2_participants() -> Result<()> {
    divide(2, MAGIKARP, 21, true, 30, 30)
}

#[test]
fn trainer_magikarp_with_2_participants() -> Result<()> {
    divide(2, MAGIKARP, 21, false, 45, 45)
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_caterpie_with_3_participants() -> Result<()> {
        divide(3, CATERPIE, 14, true, 34, 35)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_caterpie_with_3_participants() -> Result<()> {
        divide(3, CATERPIE, 14, false, 51, 52)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_magikarp_with_3_participants() -> Result<()> {
        divide(3, MAGIKARP, 21, true, 18, 20)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_magikarp_with_3_participants() -> Result<()> {
        divide(3, MAGIKARP, 21, false, 27, 30)
    }
}

#[test]
fn wild_caterpie_with_4_participants() -> Result<()> {
    divide(4, CATERPIE, 14, true, 26, 26)
}

#[test]
fn trainer_caterpie_with_4_participants() -> Result<()> {
    divide(4, CATERPIE, 14, false, 39, 39)
}

#[test]
fn wild_magikarp_with_4_participants() -> Result<()> {
    divide(4, MAGIKARP, 21, true, 15, 15)
}

#[test]
fn trainer_magikarp_with_4_participants() -> Result<()> {
    divide(4, MAGIKARP, 21, false, 22, 22)
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_caterpie_with_5_participants() -> Result<()> {
        divide(5, CATERPIE, 14, true, 20, 21)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_caterpie_with_5_participants() -> Result<()> {
        divide(5, CATERPIE, 14, false, 30, 31)
    }
}

#[test]
fn wild_magikarp_with_5_participants() -> Result<()> {
    divide(5, MAGIKARP, 21, true, 12, 12)
}

#[test]
fn trainer_magikarp_with_5_participants() -> Result<()> {
    divide(5, MAGIKARP, 21, false, 18, 18)
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_caterpie_with_6_participants() -> Result<()> {
        divide(6, CATERPIE, 14, true, 16, 17)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_caterpie_with_6_participants() -> Result<()> {
        divide(6, CATERPIE, 14, false, 24, 25)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn wild_magikarp_with_6_participants() -> Result<()> {
        divide(6, MAGIKARP, 21, true, 9, 10)
    }
}

gen3_regression! {
    "The division happens before the level multiplier. See docs/regressions.md.",
    #[test]
    fn trainer_magikarp_with_6_participants() -> Result<()> {
        divide(6, MAGIKARP, 21, false, 13, 15)
    }
}

gen3_regression! {
    "A small experience award drops to zero. See docs/regressions.md.",
    #[test]
    fn six_participants_against_level_2() -> Result<()> {
        divide(6, MAGIKARP, 2, true, 0, 1)
    }
}

#[test]
fn six_participants_against_level_3() -> Result<()> {
    divide(6, MAGIKARP, 3, true, 1, 1)
}

#[test]
fn wild_holders_none() -> Result<()> {
    roles(false, false, false, true, [14, 0, 0])
}

#[test]
fn wild_holders_1() -> Result<()> {
    roles(true, false, false, true, [14, 0, 0])
}

#[test]
fn wild_holders_2() -> Result<()> {
    roles(false, true, false, true, [7, 7, 0])
}

#[test]
fn wild_holders_2_3() -> Result<()> {
    roles(false, true, true, true, [7, 3, 3])
}

#[test]
fn wild_holders_1_2() -> Result<()> {
    roles(true, true, false, true, [10, 3, 0])
}

#[test]
fn wild_holders_1_2_3() -> Result<()> {
    roles(true, true, true, true, [9, 2, 2])
}

#[test]
fn trainer_holders_none() -> Result<()> {
    roles(false, false, false, false, [21, 0, 0])
}

gen3_regression! {
    "The two portions are boosted separately. See docs/regressions.md.",
    #[test]
    fn trainer_holders_1() -> Result<()> {
        roles(
            true,
            false,
            false,
            false,
            [if crate::GEN == 2 { 20 } else { 21 }, 0, 0],
        )
    }
}

#[test]
fn trainer_holders_2() -> Result<()> {
    roles(false, true, false, false, [10, 10, 0])
}

#[test]
fn trainer_holders_2_3() -> Result<()> {
    roles(false, true, true, false, [10, 4, 4])
}

gen3_regression! {
    "The two portions are boosted separately. See docs/regressions.md.",
    #[test]
    fn trainer_holders_1_2() -> Result<()> {
        roles(
            true,
            true,
            false,
            false,
            [if crate::GEN == 2 { 14 } else { 15 }, 4, 0],
        )
    }
}

#[test]
fn trainer_holders_1_2_3() -> Result<()> {
    roles(true, true, true, false, [13, 3, 3])
}

#[test]
fn fainted_reserve_without_exp_share() -> Result<()> {
    bench(0, false, false)
}

#[test]
fn fainted_reserve_with_exp_share() -> Result<()> {
    bench(0, false, true)
}

#[test]
fn healthy_reserve_without_exp_share() -> Result<()> {
    bench(1, false, false)
}

#[test]
fn healthy_reserve_with_exp_share() -> Result<()> {
    bench(1, false, true)
}

#[test]
fn egg_reserve_without_exp_share() -> Result<()> {
    bench(0, true, false)
}

#[test]
fn share_only() -> Result<()> {
    bonus(item::NO_ITEM, item::EXP_SHARE, [10, 10])
}

#[test]
fn lucky_egg_beside_exp_share() -> Result<()> {
    bonus(item::LUCKY_EGG, item::EXP_SHARE, [15, 10])
}

#[test]
fn lucky_egg_on_an_unused_reserve() -> Result<()> {
    bonus(item::NO_ITEM, item::LUCKY_EGG, [21, 0])
}

#[test]
fn lucky_egg_without_exp_share() -> Result<()> {
    bonus(item::LUCKY_EGG, item::NO_ITEM, [31, 0])
}

fn transfer(held: Item, first: u32, second: u32) -> Result<()> {
    let mut b = Battle::new(
        [mon(EEVEE, [SPLASH]).item(held), member()],
        [target(), target()],
    )?;
    b.turn(switch(2), SPLASH)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    let start = b.experience(Player, 1)?;
    let active = b.experience(Player, 2)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.experience(Player, 1)? - start, first);
    assert_eq!(b.experience(Player, 2)? - active, second);
    Ok(())
}
#[test]
fn participation_resets_for_the_next_opponent() -> Result<()> {
    transfer(item::NO_ITEM, 0, 21)
}
#[test]
fn the_share_holder_still_gets_the_next_award() -> Result<()> {
    transfer(item::EXP_SHARE, 10, 10)
}
