use super::*;

// The comparison build uses a five-stat system. The ratio is the same
// even though the yields and binary layouts differ. The ordinary award
// for each of these opponents is checked independently in awards/.
fn gain(species: Species, pokerus: u8) -> Result<Vec<u16>> {
    let mut b = Battle::wild(
        mon(MEW, [DRAGON_RAGE]).pokerus(pokerus),
        mon(species, [SPLASH]).level(7).hp(1),
    )?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    b.training(Player, 1)
}
fn doubles(species: Species, pokerus: u8) -> Result<()> {
    let base = gain(species, 0)?;
    assert!(base.iter().any(|&v| v > 0));
    let expected = base.iter().map(|v| v * 2).collect::<Vec<_>>();
    assert_eq!(gain(species, pokerus)?, expected);
    Ok(())
}

fn cap(cured: bool, initial: [u8; 6], expected: u8) -> Result<()> {
    let participant = mon(MEW, [DRAGON_RAGE])
        .evs(initial)
        .pokerus(if cured { 0x10 } else { 0x12 });
    let mut b = Battle::wild(participant, mon(MEW, [SPLASH]).level(7).hp(1))?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    let mut result = initial;
    result[0] = expected;
    assert_eq!(b.evs(Player, 1)?, result);
    Ok(())
}
#[test]
fn active_strain_doubles_hp() -> Result<()> {
    doubles(CATERPIE, 0x12)
}

#[test]
fn cured_strain_doubles_hp() -> Result<()> {
    doubles(CATERPIE, 0x10)
}

#[test]
fn two_points_of_hp() -> Result<()> {
    doubles(CHANSEY, 0x41)
}

#[test]
fn three_points_of_hp() -> Result<()> {
    doubles(MEW, 0x12)
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn active_strain_doubles_attack() -> Result<()> {
        doubles(BELLSPROUT, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn cured_strain_doubles_attack() -> Result<()> {
        doubles(BELLSPROUT, 0x10)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn two_points_of_attack() -> Result<()> {
        doubles(ARBOK, 0x41)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn three_points_of_attack() -> Result<()> {
        doubles(DRAGONITE, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn active_strain_doubles_defense() -> Result<()> {
        doubles(CUBONE, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn cured_strain_doubles_defense() -> Result<()> {
        doubles(CUBONE, 0x10)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn two_points_of_defense() -> Result<()> {
        doubles(CLOYSTER, 0x41)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn three_points_of_defense() -> Result<()> {
        doubles(GOLEM, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn active_strain_doubles_speed() -> Result<()> {
        doubles(MAGIKARP, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn cured_strain_doubles_speed() -> Result<()> {
        doubles(MAGIKARP, 0x10)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn two_points_of_speed() -> Result<()> {
        doubles(AERODACTYL, 0x41)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn three_points_of_speed() -> Result<()> {
        doubles(CROBAT, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn active_strain_doubles_special_attack() -> Result<()> {
        doubles(ABRA, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn cured_strain_doubles_special_attack() -> Result<()> {
        doubles(ABRA, 0x10)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn two_points_of_special_attack() -> Result<()> {
        doubles(ESPEON, 0x41)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn three_points_of_special_attack() -> Result<()> {
        doubles(ALAKAZAM, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn active_strain_doubles_special_defense() -> Result<()> {
        doubles(CHIKORITA, 0x12)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn cured_strain_doubles_special_defense() -> Result<()> {
        doubles(CHIKORITA, 0x10)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn two_points_of_special_defense() -> Result<()> {
        doubles(DEWGONG, 0x41)
    }
}

core_regression! {
    "The total EV check overwrites the Pokérus flag. See docs/regressions.md.",
    #[test]
    fn three_points_of_special_defense() -> Result<()> {
        doubles(BLASTOISE, 0x12)
    }
}

#[test]
fn active_at_246_hp_evs() -> Result<()> {
    cap(false, [246, 0, 0, 0, 0, 0], 252)
}

#[test]
fn active_at_247_hp_evs() -> Result<()> {
    cap(false, [247, 0, 0, 0, 0, 0], 252)
}

#[test]
fn active_at_251_hp_evs() -> Result<()> {
    cap(false, [251, 0, 0, 0, 0, 0], 252)
}

#[test]
fn active_at_252_hp_evs() -> Result<()> {
    cap(false, [252, 0, 0, 0, 0, 0], 252)
}

#[test]
fn active_at_504_total_evs() -> Result<()> {
    cap(false, [0, 252, 252, 0, 0, 0], 6)
}

#[test]
fn active_at_505_total_evs() -> Result<()> {
    cap(false, [0, 252, 252, 1, 0, 0], 5)
}

#[test]
fn active_at_506_total_evs() -> Result<()> {
    cap(false, [0, 252, 252, 2, 0, 0], 4)
}

#[test]
fn active_at_509_total_evs() -> Result<()> {
    cap(false, [0, 252, 252, 5, 0, 0], 1)
}

#[test]
fn active_at_510_total_evs() -> Result<()> {
    cap(false, [0, 252, 252, 6, 0, 0], 0)
}

#[test]
fn cured_at_246_hp_evs() -> Result<()> {
    cap(true, [246, 0, 0, 0, 0, 0], 252)
}

#[test]
fn cured_at_247_hp_evs() -> Result<()> {
    cap(true, [247, 0, 0, 0, 0, 0], 252)
}

#[test]
fn cured_at_251_hp_evs() -> Result<()> {
    cap(true, [251, 0, 0, 0, 0, 0], 252)
}

#[test]
fn cured_at_252_hp_evs() -> Result<()> {
    cap(true, [252, 0, 0, 0, 0, 0], 252)
}

#[test]
fn cured_at_504_total_evs() -> Result<()> {
    cap(true, [0, 252, 252, 0, 0, 0], 6)
}

#[test]
fn cured_at_505_total_evs() -> Result<()> {
    cap(true, [0, 252, 252, 1, 0, 0], 5)
}

#[test]
fn cured_at_506_total_evs() -> Result<()> {
    cap(true, [0, 252, 252, 2, 0, 0], 4)
}

#[test]
fn cured_at_509_total_evs() -> Result<()> {
    cap(true, [0, 252, 252, 5, 0, 0], 1)
}

#[test]
fn cured_at_510_total_evs() -> Result<()> {
    cap(true, [0, 252, 252, 6, 0, 0], 0)
}
