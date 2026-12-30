use crate::PROFILE;
use cse_test_suite::*;
fn check_hidden(b: &mut Emulator, side: Side, index: u8, power: u8, input: &[u8]) -> Result<()> {
    let types = [1, 2, 3, 4, 5, 7, 8, 9, 20, 21, 22, 23, 24, 25, 26, 27];
    b.set(&side.var("MoveStructType"), 0)?;
    let actual = b.call("BattleCommand_HiddenPower")?.d;
    assert_eq!(
        (b.byte(&side.var("MoveStructType"))?, actual),
        (types[usize::from(index)], power),
        "{PROFILE} {side:?} input={input:02x?}"
    );
    Ok(())
}

core_only! {


#[test]
fn hidden_power_dv_bits() -> Result<()> {
    // Exercise each type with every combination of power bits.
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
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


}

gen3_only! {
#[test]
fn hidden_power_iv_bits() -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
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

}
