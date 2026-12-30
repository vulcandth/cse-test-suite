use super::*;
use crate::support::sides::{both_sides, builder, play};

fn haze(side: Side, stat: Stat, action: Move, expected: i8) -> Result<()> {
    let mut b = builder(side, mon(MEW, [HAZE, SPLASH]), foe())
        .stage(side, stat, 3)
        .stage(side.other(), stat, -3)
        .start()?;
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.after.active(side).stage(stat), expected);
    assert_eq!(t.after.active(side.other()).stage(stat), -expected);
    Ok(())
}

macro_rules! stat_checks {
    ($name:ident,$stat:ident) => {
        mod $name {
            use super::*;
            both_sides!(haze_resets_both_stages, haze($stat, HAZE, 0));
            both_sides!(splash_leaves_both_stages, haze($stat, SPLASH, 3));
        }
    };
}
stat_checks!(attack, Attack);
stat_checks!(defense, Defense);
stat_checks!(speed, Speed);
stat_checks!(special_attack, SpAttack);
stat_checks!(special_defense, SpDefense);
stat_checks!(accuracy, Accuracy);
stat_checks!(evasion, Evasion);
