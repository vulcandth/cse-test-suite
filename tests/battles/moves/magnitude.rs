use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MAGNITUDE, types::GROUND, 30, None, Some(100))
}

use crate::support::sides::{battle, both_sides, play};

// Level 50, equal Attack and Defense, no STAB or type modifier. Choose
// an interior byte in each probability band to avoid boundary rounding.
fn power(side: Side, roll: u8, expected: u16) -> Result<()> {
    let mut b = battle(side, mon(MEW, [MAGNITUDE]), mon(MEW, [SPLASH]))?;
    let t = play(
        b.optional_roll_for("BattleCommand_GetMagnitude", roll),
        side,
        MAGNITUDE,
        SPLASH,
    )?;
    let loss = t.before.active(side.other()).hp - t.after.active(side.other()).hp;
    assert_eq!(loss, expected);
    assert!(t.messages.has("MagnitudeText"));
    assert_eq!(t.hits_by(side).next().unwrap().movement, MAGNITUDE);
    Ok(())
}

both_sides!(
    magnitude_4_has_power_10,
    power(5, 6),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_5_has_power_30,
    power(25, 15),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_6_has_power_50,
    power(64, 24),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_7_has_power_70,
    power(128, 32),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_8_has_power_90,
    power(192, 41),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_9_has_power_110,
    power(230, 50),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    magnitude_10_has_power_150,
    power(251, 68),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

fn control(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [EARTHQUAKE]), mon(MEW, [SPLASH]))?;
    let t = play(&mut b, side, EARTHQUAKE, SPLASH)?;
    assert_eq!(t.hits_by(side).next().unwrap().damage(), 46);
    Ok(())
}
both_sides!(earthquake_uses_ordinary_ground_damage, control());
