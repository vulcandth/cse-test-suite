use crate::PROFILE;
use cse_test_suite::*;

core_only! {
#[test]
fn low_kick_fixed_power() -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(0x43)?;
        for target in [25, 143] {
            b.species(side.other(), target)?;
            assert_eq!(
                b.call("BattleCommand_DamageStats")?.d,
                50,
                "{side:?} target #{target}"
            );
        }
    }
    Ok(())
}

}

gen3_only! {


fn kick(target: u16, power: u8) -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        b.load_move(0x43)?;
        b.species(side, 25)?;
        b.species(side.other(), target)?;
        b.call("BattleCommand_DamageStats")?;
        assert_eq!(
            b.call("BattleCommand_LowKick")?.d,
            power,
            "{side:?}, target #{target}"
        );
    }
    Ok(())
}

#[test]
fn low_kick_weight_bands() -> Result<()> {
    for (target, power) in [(25, 20), (2, 40), (88, 60), (6, 80), (112, 100), (143, 120)] {
        kick(target, power)?;
    }
    Ok(())
}

#[test]
fn low_kick_exact_10kg() -> Result<()> {
    kick(129, 40)
}
#[test]
fn low_kick_exact_100kg() -> Result<()> {
    kick(3, 100)
}

#[test]
fn low_kick_uses_full_species_index() -> Result<()> {
    kick(298, 20)?; // Azurill
    kick(321, 120) // Wailord
}


}
