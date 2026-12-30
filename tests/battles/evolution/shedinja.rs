//! Generation III copies Ninjask's moves after the three possible offers
//! at 20. The original Nincada may already know four moves (CSE issue 38).
use super::*;

fn nincada() -> Mon {
    mon(NINCADA, [SCRATCH, HARDEN, LEECH_LIFE, SAND_ATTACK])
        .level(19)
        .xp_to_next(1)
        .caught_location(2)
        .caught_level(7)
        .caught_ball(item::GREAT_BALL)
        .item(item::BIG_PEARL)
        .pp_ups(LEECH_LIFE, 1)
        .pp(LEECH_LIFE, 3)
}

fn climb(team: Vec<Mon>, enemy: Mon, wild: bool) -> Result<Battle> {
    let builder = Battle::builder(team, enemy);
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    let t = b.turn(SCRATCH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(b.party(Player, 1)?.level, 20);
    check(&b, 1, NINCADA)?;
    Ok(b)
}
fn offers(b: &mut Battle, mask: u8) {
    for (i, (old, new)) in [
        (HARDEN, DOUBLE_TEAM),
        (LEECH_LIFE, FURY_CUTTER),
        (SAND_ATTACK, SCREECH),
    ]
    .into_iter()
    .enumerate()
    {
        if mask & (1 << i) == 0 {
            b.decline_move(new);
        } else {
            b.replace_move(old, new);
        }
    }
}

fn receive(member: Mon, foe: Mon, wild: bool, mask: u8) -> Result<Battle> {
    let mut b = climb(vec![member], foe, wild)?;
    offers(&mut b, mask);
    let end = b.finish()?;
    assert_eq!(end.learned_moves.len(), mask.count_ones() as usize);
    check(&b, 1, NINJASK)?;
    assert_eq!(b.emulator().byte("wPartyCount")?, 2);
    check(&b, 2, SHEDINJA)?;
    Ok(b)
}

fn moves(mask: u8) -> Result<()> {
    let b = receive(nincada(), target(), false, mask)?;
    let mut want = [SCRATCH, HARDEN, LEECH_LIFE, SAND_ATTACK];
    for (i, movement) in [DOUBLE_TEAM, FURY_CUTTER, SCREECH].into_iter().enumerate() {
        if mask & (1 << i) != 0 {
            want[i + 1] = movement;
        }
    }
    let first = b.party(Player, 1)?;
    let second = b.party(Player, 2)?;
    assert_eq!(first.moves, want);
    assert_eq!(second.moves, want);
    assert_eq!(first.remaining_pp, second.remaining_pp);
    assert_eq!(first.pp_up_counts, second.pp_up_counts);
    assert_eq!(second.level, 20);
    assert_eq!(first.item, item::BIG_PEARL);
    Ok(())
}
fn space(size: usize, egg_last: bool) -> Result<()> {
    let mut team = vec![nincada()];
    for i in 1..size {
        team.push(if egg_last && i + 1 == size {
            egg(TOGEPI, [GROWL])
        } else {
            mon(EEVEE, [GROWL])
        });
    }
    let mut b = climb(team, target(), false)?;
    let last = b.party(Player, size as u8)?;
    offers(&mut b, 7);
    b.finish()?;
    check(&b, 1, NINJASK)?;
    assert_eq!(b.emulator().byte("wPartyCount")?, 6);
    assert_eq!(b.party(Player, size as u8)?, last);
    check(
        &b,
        6,
        if size == 5 {
            SHEDINJA
        } else if egg_last {
            TOGEPI
        } else {
            EEVEE
        },
    )
}
#[test]
fn with_three_open_move_slots() -> Result<()> {
    let mut b = climb(
        vec![mon(NINCADA, [SCRATCH]).level(19).xp_to_next(1)],
        target(),
        false,
    )?;
    let end = b.finish()?;
    assert_eq!(
        end.learned_moves,
        [(1, DOUBLE_TEAM), (1, FURY_CUTTER), (1, SCREECH)]
    );
    check(&b, 2, SHEDINJA)?;
    assert_eq!(
        b.party(Player, 2)?.moves,
        [SCRATCH, DOUBLE_TEAM, FURY_CUTTER, SCREECH]
    );
    Ok(())
}
#[test]
fn cancellation_creates_no_second_member() -> Result<()> {
    let mut b = climb(vec![nincada()], target(), false)?;
    b.cancel_evolution(1);
    let end = b.finish()?;
    assert!(end.learned_moves.is_empty());
    assert_eq!(b.emulator().byte("wPartyCount")?, 1);
    check(&b, 1, NINCADA)
}

#[test]
fn accept_none() -> Result<()> {
    moves(0)
}

#[test]
fn accept_double_team() -> Result<()> {
    moves(1)
}

#[test]
fn accept_fury_cutter() -> Result<()> {
    moves(2)
}

#[test]
fn accept_double_team_and_fury_cutter() -> Result<()> {
    moves(3)
}

#[test]
fn accept_screech() -> Result<()> {
    moves(4)
}

#[test]
fn accept_double_team_and_screech() -> Result<()> {
    moves(5)
}

#[test]
fn accept_fury_cutter_and_screech() -> Result<()> {
    moves(6)
}

#[test]
fn accept_all_three() -> Result<()> {
    moves(7)
}

#[test]
fn party_of_5() -> Result<()> {
    space(5, false)
}

#[test]
fn party_of_5_including_egg() -> Result<()> {
    space(5, true)
}

#[test]
fn party_of_6() -> Result<()> {
    space(6, false)
}

#[test]
fn party_of_6_including_egg() -> Result<()> {
    space(6, true)
}

fn hp(wild: bool, level: u8) -> Result<()> {
    let b = receive(nincada(), target().level(level), wild, 0)?;
    let p = b.party(Player, 2)?;
    assert_eq!((p.hp, p.max_hp), (1, 1));
    Ok(())
}
fn stats(wild: bool, level: u8) -> Result<()> {
    let b = receive(nincada(), target().level(level), wild, 0)?;
    let p = b.party(Player, 2)?;
    // Level 20, Hardy and 31 IVs. The one Speed EV rounds down.
    assert_eq!(
        [p.attack, p.defense, p.speed, p.sp_attack, p.sp_defense],
        [47, 29, 27, 23, 23]
    );
    Ok(())
}
fn held(wild: bool, item: Item) -> Result<()> {
    let b = receive(nincada(), target().item(item), wild, 0)?;
    assert_eq!(b.party(Player, 2)?.item, item::NO_ITEM);
    Ok(())
}
fn fields(wild: bool) -> Result<()> {
    let b = receive(
        nincada()
            .ot_id(if wild { 0 } else { 4236 })
            .nature(nature::BOLD)
            .female(true)
            .ivs([15, 28, 9, 11, 8, 0])
            .evs([12, 0, 25, 0, 0, 32])
            .happiness(181),
        target(),
        wild,
        0,
    )?;
    let e = b.emulator();
    for field in ["ID", "Personality"] {
        assert_eq!(
            e.read::<2>(&format!("wPartyMon1{field}"))?,
            e.read::<2>(&format!("wPartyMon2{field}"))?
        );
    }
    assert_eq!(e.read::<4>("wPartyMon1IVs")?, e.read::<4>("wPartyMon2IVs")?);
    assert_eq!(b.experience(Player, 1)?, b.experience(Player, 2)?);
    assert_eq!(b.evs(Player, 1)?, b.evs(Player, 2)?);
    assert_eq!(b.happiness(Player, 1)?, b.happiness(Player, 2)?);
    Ok(())
}
fn origin(wild: bool) -> Result<()> {
    let b = receive(nincada(), target(), wild, 0)?;
    let e = b.emulator();
    assert_eq!(
        e.read::<3>("wPartyMon2CaughtData")?,
        e.read::<3>("wPartyMon1CaughtData")?
    );
    Ok(())
}
fn condition(wild: bool, status: Status) -> Result<()> {
    let b = receive(nincada().status(status), target(), wild, 0)?;
    assert_eq!(b.party(Player, 1)?.status, status);
    assert_eq!(b.party(Player, 2)?.status, Status::Healthy);
    Ok(())
}

#[test]
#[ignore = "Shedinja arrives fainted. See docs/regressions.md."]
fn hp_after_wild_level_5() -> Result<()> {
    hp(true, 5)
}

#[test]
#[ignore = "Shedinja arrives fainted. See docs/regressions.md."]
fn hp_after_wild_level_6() -> Result<()> {
    hp(true, 6)
}

#[test]
#[ignore = "The opposing Pokémon affects Shedinja’s stats. See docs/regressions.md."]
fn stats_after_wild_level_5() -> Result<()> {
    stats(true, 5)
}

#[test]
#[ignore = "The opposing Pokémon affects Shedinja’s stats. See docs/regressions.md."]
fn stats_after_wild_level_6() -> Result<()> {
    stats(true, 6)
}

#[test]
fn fields_after_wild() -> Result<()> {
    fields(true)
}

#[test]
#[ignore = "Shedinja gets a gift location. See docs/regressions.md."]
fn origin_after_wild() -> Result<()> {
    origin(true)
}

#[test]
fn wild_target_with_no_item() -> Result<()> {
    held(true, item::NO_ITEM)
}

#[test]
#[ignore = "Shedinja receives the opposing item. See docs/regressions.md."]
fn wild_target_with_spell_tag() -> Result<()> {
    held(true, item::SPELL_TAG)
}

#[test]
#[ignore = "Shedinja receives the opposing item. See docs/regressions.md."]
fn wild_target_with_berry() -> Result<()> {
    held(true, item::BERRY)
}

#[test]
fn wild_nincada_with_healthy() -> Result<()> {
    condition(true, Status::Healthy)
}

#[test]
#[ignore = "Shedinja arrives with Ninjask’s status. See docs/regressions.md."]
fn wild_nincada_with_poison() -> Result<()> {
    condition(true, Status::Poison)
}

#[test]
#[ignore = "Shedinja arrives with Ninjask’s status. See docs/regressions.md."]
fn wild_nincada_with_burn() -> Result<()> {
    condition(true, Status::Burn)
}

#[test]
#[ignore = "Shedinja arrives fainted. See docs/regressions.md."]
fn hp_after_trainer_level_5() -> Result<()> {
    hp(false, 5)
}

#[test]
#[ignore = "Shedinja arrives fainted. See docs/regressions.md."]
fn hp_after_trainer_level_6() -> Result<()> {
    hp(false, 6)
}

#[test]
fn stats_after_trainer_level_5() -> Result<()> {
    stats(false, 5)
}

#[test]
fn stats_after_trainer_level_6() -> Result<()> {
    stats(false, 6)
}

#[test]
fn fields_after_trainer() -> Result<()> {
    fields(false)
}

#[test]
#[ignore = "Shedinja gets a gift location. See docs/regressions.md."]
fn origin_after_trainer() -> Result<()> {
    origin(false)
}

#[test]
fn trainer_target_with_no_item() -> Result<()> {
    held(false, item::NO_ITEM)
}

#[test]
#[ignore = "Shedinja receives the opposing item. See docs/regressions.md."]
fn trainer_target_with_spell_tag() -> Result<()> {
    held(false, item::SPELL_TAG)
}

#[test]
#[ignore = "Shedinja receives the opposing item. See docs/regressions.md."]
fn trainer_target_with_berry() -> Result<()> {
    held(false, item::BERRY)
}

#[test]
fn trainer_nincada_with_healthy() -> Result<()> {
    condition(false, Status::Healthy)
}

#[test]
#[ignore = "Shedinja arrives with Ninjask’s status. See docs/regressions.md."]
fn trainer_nincada_with_poison() -> Result<()> {
    condition(false, Status::Poison)
}

#[test]
#[ignore = "Shedinja arrives with Ninjask’s status. See docs/regressions.md."]
fn trainer_nincada_with_burn() -> Result<()> {
    condition(false, Status::Burn)
}

fn initial(species: Species, hp: u16) -> Result<()> {
    let b = Battle::new(mon(species, [SCRATCH]).level(20), target())?;
    let p = b.party(Player, 1)?;
    assert_eq!((p.hp, p.max_hp), (hp, hp));
    Ok(())
}
#[test]
fn party_shedinja_has_one_hp() -> Result<()> {
    initial(SHEDINJA, 1)
}
#[test]
fn party_ninjask_uses_ordinary_hp() -> Result<()> {
    initial(NINJASK, 60)
}

fn sentret(held: Item) -> Result<()> {
    // A wild Sentret can carry a Berry. Use its normal HP and a legal
    // four-move Nincada. A single Scratch defeats the level 2 target.
    let foe = mon(SENTRET, [SCRATCH]).level(2).item(held);
    let mut b = Battle::wild(nincada(), foe)?;
    let t = b.turn(SCRATCH, SCRATCH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(t.after.opponent.item, held);
    offers(&mut b, 1);
    b.finish()?;
    check(&b, 2, SHEDINJA)?;
    assert_eq!(b.party(Player, 2)?.item, item::NO_ITEM);
    Ok(())
}
#[test]
#[ignore = "Shedinja receives the opposing item. See docs/regressions.md."]
fn wild_sentret_carrying_berry() -> Result<()> {
    sentret(item::BERRY)
}
#[test]
fn wild_sentret_without_berry() -> Result<()> {
    sentret(item::NO_ITEM)
}
#[test]
fn a_poke_ball_in_the_bag_is_not_spent() -> Result<()> {
    let mut b = Battle::builder(nincada(), target())
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    let t = b.turn(SCRATCH, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    offers(&mut b, 0);
    b.finish()?;
    check(&b, 2, SHEDINJA)?;
    assert_eq!(b.quantity(item::POKE_BALL)?, 1);
    Ok(())
}

fn offspring(ivs: u8, other: u8, expected: [u16; 5]) -> Result<()> {
    let b = receive(nincada().ivs([ivs; 6]), target().ivs([other; 6]), false, 0)?;
    let p = b.party(Player, 2)?;
    assert_eq!(
        b.emulator().read::<4>("wPartyMon1IVs")?,
        b.emulator().read::<4>("wPartyMon2IVs")?
    );
    assert_eq!(
        [p.attack, p.defense, p.speed, p.sp_attack, p.sp_defense],
        expected
    );
    Ok(())
}

#[test]
#[ignore = "The opposing Pokémon affects Shedinja’s stats. See docs/regressions.md."]
fn nincada_with_low_ivs() -> Result<()> {
    offspring(0, 31, [41, 23, 21, 17, 17])
}
#[test]
#[ignore = "The opposing Pokémon affects Shedinja’s stats. See docs/regressions.md."]
fn magikarp_with_low_ivs() -> Result<()> {
    offspring(31, 0, [47, 29, 27, 23, 23])
}
#[test]
fn both_with_low_ivs() -> Result<()> {
    offspring(0, 0, [41, 23, 21, 17, 17])
}
#[test]
fn origin_of_a_gift() -> Result<()> {
    let b = receive(
        nincada().caught_location(126).caught_level(0),
        target(),
        false,
        0,
    )?;
    let e = b.emulator();
    assert_eq!(
        e.read::<3>("wPartyMon2CaughtData")?,
        e.read::<3>("wPartyMon1CaughtData")?
    );
    Ok(())
}
