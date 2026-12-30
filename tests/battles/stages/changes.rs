//! docs/sources.md#stat-stages. Use the link-mode flag to remove the extra AI miss roll.
use crate::PROFILE;
use cse_test_suite::*;

const LEVELS: [&str; 7] = [
    "AtkLevel",
    "DefLevel",
    "SpdLevel",
    "SAtkLevel",
    "SDefLevel",
    "AccLevel",
    "EvaLevel",
];

fn fixture(side: Side) -> Result<Emulator> {
    let mut b = Emulator::new(PROFILE, side)?;
    b.set("wLinkMode", 2)?;
    for s in SIDES {
        b.write(&s.var("StatLevels"), &[7; 7])?;
        b.write(&s.var("Stats"), &[0, 100, 0, 100, 0, 100, 0, 100, 0, 100])?;
        b.put_word(&s.mon("Speed"), 100)?;
    }
    Ok(b)
}

fn check_stat(index: usize, stat: &str) -> Result<()> {
    for side in SIDES {
        for (suffix, delta) in [("Up", 1i8), ("Up2", 2), ("Down", -1), ("Down2", -2)] {
            let target = if delta > 0 { side } else { side.other() };
            let command = format!("BattleCommand_{stat}{suffix}");
            // Neutral, one stage from the limit, and already capped.
            for initial in [0, 5 * delta.signum(), 6 * delta.signum()] {
                let mut b = fixture(side)?;
                b.set(&target.var(LEVELS[index]), (7 + initial) as u8)?;
                b.call(&command)?;
                let expected = (initial + delta).clamp(-6, 6);
                for s in SIDES {
                    for (i, field) in LEVELS.iter().enumerate() {
                        let wanted = if s == target && i == index {
                            expected
                        } else {
                            0
                        };
                        assert_eq!(
                            b.byte(&s.var(field))? as i8 - 7,
                            wanted,
                            "{PROFILE} {side:?} {command} from {initial}, reading {s:?} {field}"
                        );
                    }
                }
                assert_eq!(
                    b.byte("wFailedMessage")? != 0,
                    initial == expected,
                    "{command} from {initial}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn attack() -> Result<()> {
    check_stat(0, "Attack")
}
#[test]
fn defense() -> Result<()> {
    check_stat(1, "Defense")
}
#[test]
fn speed() -> Result<()> {
    check_stat(2, "Speed")
}
#[test]
fn special_attack() -> Result<()> {
    check_stat(3, "SpecialAttack")
}
#[test]
fn special_defense() -> Result<()> {
    check_stat(4, "SpecialDefense")
}
#[test]
fn accuracy() -> Result<()> {
    check_stat(5, "Accuracy")
}
#[test]
fn evasion() -> Result<()> {
    check_stat(6, "Evasion")
}

#[test]
fn growl_blocked_by_mist_or_substitute() -> Result<()> {
    for side in SIDES {
        for (flag, expected) in [(0, 6), (1 << 1, 7), (1 << 4, 7)] {
            let mut b = fixture(side)?;
            b.load_move(0x2d)?;
            b.set(&side.other().var("SubStatus4"), flag)?;
            b.call("BattleCommand_AttackDown")?;
            assert_eq!(
                b.byte(&side.other().var("AtkLevel"))?,
                expected,
                "{side:?} flag={flag}"
            );
        }
    }
    Ok(())
}
