//! Exercise the byte calculation separately from the turn-level hit rolls.
use super::*;
use cse_test_suite::Emulator;

fn stages(side: Side, identified: bool) -> Result<()> {
    let mut b = Emulator::new(crate::PROFILE, side)?;
    let (user, target) = if side == Player {
        ("Player", "Enemy")
    } else {
        ("Enemy", "Player")
    };
    let base = format!("w{user}MoveStructAccuracy");
    let accuracy = format!("w{user}AccLevel");
    let evasion = format!("w{target}EvaLevel");
    let status = format!("w{target}SubStatus1");
    b.set(&status, if identified { 1 << 3 } else { 0 })?;

    // Gen III truncates once, after combining the stages. Check the minimum
    // and saturation as well as the 84/85 boundary at triple accuracy.
    let percent = [33u16, 36, 43, 50, 60, 75, 100, 133, 166, 200, 233, 266, 300];
    for a in -6i8..=6 {
        b.set(&accuracy, (7 + a) as u8)?;
        for e in -6i8..=6 {
            b.set(&evasion, (7 + e) as u8)?;
            let stage = if identified { a } else { (a - e).clamp(-6, 6) };
            let factor = percent[(6 + stage) as usize];
            for byte in [1, 84, 85, 86, 127, 140, 191, 255] {
                b.set(&base, byte)?;
                let result = b.call("BattleCommand_CheckHit.StatModifiers")?;
                let expected = (u32::from(byte) * u32::from(factor) / 100).clamp(1, 255);
                assert_eq!(
                    (result.b, b.byte(&base)?),
                    (expected as u8, byte),
                    "accuracy {a}, evasion {e}, base {byte}"
                );
            }
        }
    }
    Ok(())
}

both_sides!(all_stage_pairs, stages(false));
both_sides!(all_stage_pairs_after_foresight, stages(true));
