//! Generation II rules. See docs/sources.md#hidden-power and #low-kick.
mod common;
use common::*;
use cse_test_suite::*;

#[test]
fn hidden_power_dv_bits() -> Result<()> {
    // Exercise each type with every combination of power bits.
    for side in SIDES {
        let mut b = Battle::new(PROFILE, side)?;
        b.load_move(0xed)?;
        for t in 0..16u8 {
            for high in 0..16u8 {
                for special in 0..4 {
                    let atk = (t >> 2) | (high & 8);
                    let def = (t & 3) | ((high & 4) << 1);
                    let speed = (high & 2) << 2;
                    let spc = special | ((high & 1) << 3);
                    let dvs = [atk << 4 | def, speed << 4 | spc];
                    b.write(&side.mon("DVs"), &dvs)?;
                    let power = 31 + (5 * high + special) / 2;
                    check_hidden(&mut b, side, t, power, &dvs)?;
                }
            }
        }
    }
    Ok(())
}

#[test]
fn low_kick_fixed_power() -> Result<()> {
    for side in SIDES {
        let mut b = Battle::new(PROFILE, side)?;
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
