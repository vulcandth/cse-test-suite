use crate::support::bag;
use crate::support::prelude::*;

gen3_regression! {
    "X Accuracy bypasses the accuracy check. See docs/regressions.md.",
    #[test]
    fn accuracy_stage_depends_on_generation() -> Result<()> {
        bag::stat(
            item::X_ACCURACY,
            Accuracy,
            if crate::GEN == 2 { 0 } else { 1 },
        )
    }
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_ACCURACY, Attack, 0)
}

fn hit(use_boost: bool, expected: usize) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH, SING]), mon(SNORLAX, [SPLASH]))
        .bag([(item::X_ACCURACY, 1)])
        .start()?;
    if use_boost {
        b.turn(use_item(item::X_ACCURACY), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
    }
    b.optional_rolls([255, 255, 255]);
    let t = b.turn(SING, SPLASH)?;
    assert_eq!(t.accuracy_checks.len(), expected);
    Ok(())
}

gen3_regression! {
    "X Accuracy bypasses the accuracy check. See docs/regressions.md.",
    #[test]
    fn sing_after_x_accuracy() -> Result<()> {
        hit(true, usize::from(crate::GEN == 3))
    }
}

#[test]
fn sing_without_x_accuracy() -> Result<()> {
    hit(false, 1)
}
