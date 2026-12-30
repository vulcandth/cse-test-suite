use cse_test_suite::*;
mod damage;
mod screens;
mod stages;
mod substitute;
mod type_chart;

pub const PROFILE: &str = env!("CARGO_CRATE_NAME");

pub fn check_hidden(b: &mut Battle, side: Side, index: u8, power: u8, input: &[u8]) -> Result<()> {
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
