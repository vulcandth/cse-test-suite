//! Generation III rules. See docs/sources.md#hidden-power and #low-kick.
mod common;
use common::*;
use cse_test_suite::*;

fn kick(target: u16, power: u8) -> Result<()> {
    for side in SIDES {
        let mut b = Battle::new(PROFILE, side)?;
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

#[test]
fn hidden_power_iv_bits() -> Result<()> {
    for side in SIDES {
        let mut b = Battle::new(PROFILE, side)?;
        b.load_move(0xed)?;
        for parity in 0..64u16 {
            for second in 0..64u16 {
                let [hp, atk, def, speed, spa, spd] = std::array::from_fn(|i| {
                    28 | ((parity >> i) & 1) as u8 | (((second >> i) & 1) as u8) << 1
                });
                // CSE stores Speed across the upper bits of Attack and Defense.
                // HP uses the same arrangement over the two special stats.
                let ivs = [
                    atk | (speed >> 3) << 5,
                    def | speed << 5,
                    spa | (hp >> 3) << 5,
                    spd | hp << 5,
                ];
                b.write(&side.mon("IVs"), &ivs)?;
                check_hidden(
                    &mut b,
                    side,
                    (15 * parity / 63) as u8,
                    (30 + 40 * second / 63) as u8,
                    &ivs,
                )?;
            }
        }
    }
    Ok(())
}
