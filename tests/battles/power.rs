mod flail;
mod hidden_power;
mod low_kick;
mod reversal;

use crate::PROFILE;
use cse_test_suite::*;
fn check(side: Side, move_index: u16, hp: u16, max: u16, expected: u8) -> Result<()> {
    let mut b = Emulator::new(PROFILE, side)?;
    b.load_move(move_index)?;
    b.put_word(&side.mon("HP"), hp)?;
    b.put_word(&side.mon("MaxHP"), max)?;
    assert_eq!(
        b.reversal_power()?,
        expected,
        "{PROFILE} {side:?} move {move_index:#x}, HP {hp}/{max}"
    );
    Ok(())
}
