//! docs/sources.md#fixed-damage and #flail-and-reversal.
use super::*;

fn fixed(index: u16, cases: &[(u8, u16, u16)]) -> Result<()> {
    for side in SIDES {
        let mut b = Battle::new(PROFILE, side)?;
        b.load_move(index)?;
        for &(level, hp, damage) in cases {
            b.set(&side.mon("Level"), level)?;
            b.put_word(&side.other().mon("HP"), hp)?;
            b.put_word("wCurDamage", 0xffff)?;
            b.call("BattleCommand_ConstantDamage")?;
            assert_eq!(
                b.word("wCurDamage")?,
                damage,
                "{PROFILE} {side:?} level {level}, target HP {hp}"
            );
        }
    }
    Ok(())
}

#[test]
fn sonic_boom() -> Result<()> {
    fixed(0x31, &[(5, 100, 20), (100, 100, 20)])
}
#[test]
fn dragon_rage() -> Result<()> {
    fixed(0x52, &[(5, 100, 40), (100, 100, 40)])
}
#[test]
fn seismic_toss() -> Result<()> {
    fixed(0x45, &[(5, 200, 5), (50, 200, 50), (100, 200, 100)])
}
#[test]
fn night_shade() -> Result<()> {
    fixed(0x65, &[(5, 200, 5), (50, 200, 50), (100, 200, 100)])
}
#[test]
fn super_fang() -> Result<()> {
    fixed(
        0xa2,
        &[
            (50, 1, 1),
            (50, 2, 1),
            (50, 3, 1),
            (50, 4, 2),
            (50, 255, 127),
            (50, 256, 128),
            (50, 513, 256),
        ],
    )
}

fn thresholds(index: u16, max: u16) -> Result<()> {
    for side in SIDES {
        for (step, before, after) in [
            (2, 200, 150),
            (5, 150, 100),
            (10, 100, 80),
            (17, 80, 40),
            (33, 40, 20),
        ] {
            let boundary = (max * step).div_ceil(48);
            for (hp, expected) in [(boundary - 1, before), (boundary, after)] {
                let mut b = Battle::new(PROFILE, side)?;
                b.load_move(index)?;
                b.put_word(&side.mon("HP"), hp)?;
                b.put_word(&side.mon("MaxHP"), max)?;
                assert_eq!(
                    b.reversal_power()?,
                    expected,
                    "{PROFILE} {side:?} move {index:#x}, HP {hp}/{max}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn reversal() -> Result<()> {
    thresholds(0xb3, 97)
}
#[test]
fn flail() -> Result<()> {
    thresholds(0xaf, 97)
}
#[test]
fn reversal_large_hp() -> Result<()> {
    thresholds(0xb3, 316)
}
#[test]
fn flail_large_hp() -> Result<()> {
    thresholds(0xaf, 316)
}

fn uneven(max: u16, hp: u16, expected: u8) -> Result<()> {
    let mut observed = vec![];
    for movement in [0xaf, 0xb3] {
        for side in SIDES {
            let mut b = Battle::new(PROFILE, side)?;
            b.load_move(movement)?;
            b.put_word(&side.mon("HP"), hp)?;
            b.put_word(&side.mon("MaxHP"), max)?;
            observed.push(b.reversal_power()?);
        }
    }
    assert_eq!(
        observed, [expected; 4],
        "{PROFILE} {hp}/{max}, Flail then Reversal, player then enemy"
    );
    Ok(())
}

#[test]
fn uneven_max_hp_controls() -> Result<()> {
    uneven(325, 114, 80)?;
    uneven(325, 116, 40)?;
    uneven(324, 115, 40)?;
    uneven(325, 222, 40)?;
    uneven(325, 224, 20)?;
    uneven(324, 223, 20)?;
    uneven(522, 357, 40)?;
    uneven(522, 359, 20)?;
    uneven(520, 358, 20)
}

#[test]
#[ignore = "CSE rounds maximum HP down to 324, see docs/regressions.md"]
fn uneven_max_hp_115_of_325() -> Result<()> {
    uneven(325, 115, 80)
}

#[test]
#[ignore = "CSE rounds maximum HP down to 324, see docs/regressions.md"]
fn uneven_max_hp_223_of_325() -> Result<()> {
    uneven(325, 223, 40)
}

#[test]
#[ignore = "CSE rounds maximum HP down to 520, see docs/regressions.md"]
fn uneven_max_hp_358_of_522() -> Result<()> {
    uneven(522, 358, 40)
}
