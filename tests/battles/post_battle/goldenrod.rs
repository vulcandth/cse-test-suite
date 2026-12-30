//! Check the two-byte gate using CSE's GBC random interface.
//! The strain byte encoding in the Core-only cases is specific to GSC.
use super::pokerus::snapshot;
use super::*;

fn roll(add: u8, sub: u8, yes: bool) -> Result<()> {
    let mut b = win(lead(), true, false)?;
    // A failed Shuckle roll, then the two independent Pokérus bytes.
    b.after_roll(255, 255).after_roll(add, sub);
    if yes {
        b.after_roll(0, 0).after_roll(0x12, 0);
    }
    b.finish()?;
    assert_eq!(b.pokerus(Player, 1)? != 0, yes);
    Ok(())
}
#[test]
fn no_new_case_before_reaching_goldenrod() -> Result<()> {
    let mut b = win(lead(), false, false)?;
    let end = b.finish()?;
    assert!(end.rolls.is_empty());
    assert_eq!(b.pokerus(Player, 1)?, 0);
    Ok(())
}

fn slot(index: u8) -> Result<()> {
    let mut b = win(vec![lead(); 6], true, false)?;
    b.after_roll(255, 255)
        .after_roll(0, 2)
        .after_roll(index, 0)
        .after_roll(0x12, 0)
        .finish()?;
    let v = snapshot(&b)?;
    assert_ne!(v[usize::from(index & 7)], 0);
    assert_eq!(v.into_iter().filter(|&byte| byte != 0).count(), 1);
    Ok(())
}
#[test]
fn a_cured_member_is_immune_to_a_new_case() -> Result<()> {
    let mut b = win([lead(), lead().pokerus(0x10)], true, false)?;
    b.after_roll(255, 255)
        .after_roll(0, 2)
        .after_roll(1, 0)
        .finish()?;
    assert_eq!(snapshot(&b)?, [0, 0x10]);
    Ok(())
}
#[test]
fn an_out_of_range_selection_is_repeated() -> Result<()> {
    let mut b = win([lead(), lead()], true, false)?;
    b.after_roll(255, 255)
        .after_roll(0, 2)
        .after_roll(7, 0)
        .after_roll(2, 0)
        .after_roll(1, 0)
        .after_roll(0x12, 0)
        .finish()?;
    let result = snapshot(&b)?;
    assert_eq!(result[0], 0);
    assert_ne!(result[1], 0);
    Ok(())
}

#[test]
fn pair_0_0() -> Result<()> {
    roll(0, 0, true)
}

#[test]
fn pair_0_1() -> Result<()> {
    roll(0, 1, true)
}

#[test]
fn pair_0_2() -> Result<()> {
    roll(0, 2, true)
}

#[test]
fn pair_0_3() -> Result<()> {
    roll(0, 3, false)
}

#[test]
fn pair_0_255() -> Result<()> {
    roll(0, 255, false)
}

#[test]
fn pair_1_0() -> Result<()> {
    roll(1, 0, false)
}

#[test]
fn pair_1_1() -> Result<()> {
    roll(1, 1, false)
}

#[test]
fn pair_1_2() -> Result<()> {
    roll(1, 2, false)
}

#[test]
fn pair_1_3() -> Result<()> {
    roll(1, 3, false)
}

#[test]
fn pair_1_255() -> Result<()> {
    roll(1, 255, false)
}

#[test]
fn pair_255_0() -> Result<()> {
    roll(255, 0, false)
}

#[test]
fn pair_255_1() -> Result<()> {
    roll(255, 1, false)
}

#[test]
fn pair_255_2() -> Result<()> {
    roll(255, 2, false)
}

#[test]
fn pair_255_3() -> Result<()> {
    roll(255, 3, false)
}

#[test]
fn pair_255_255() -> Result<()> {
    roll(255, 255, false)
}

#[test]
fn slot_1() -> Result<()> {
    slot(0)
}

#[test]
fn slot_1_with_high_bits() -> Result<()> {
    slot(248)
}

#[test]
fn slot_2() -> Result<()> {
    slot(1)
}

#[test]
fn slot_2_with_high_bits() -> Result<()> {
    slot(249)
}

#[test]
fn slot_3() -> Result<()> {
    slot(2)
}

#[test]
fn slot_3_with_high_bits() -> Result<()> {
    slot(250)
}

#[test]
fn slot_4() -> Result<()> {
    slot(3)
}

#[test]
fn slot_4_with_high_bits() -> Result<()> {
    slot(251)
}

#[test]
fn slot_5() -> Result<()> {
    slot(4)
}

#[test]
fn slot_5_with_high_bits() -> Result<()> {
    slot(252)
}

#[test]
fn slot_6() -> Result<()> {
    slot(5)
}

#[test]
fn slot_6_with_high_bits() -> Result<()> {
    slot(253)
}

core_only! {
    fn strain(input: u8, want: u8) -> Result<()> {
        let mut b = win(lead(), true, false)?;
        b.after_roll(255, 255)
            .after_roll(0, 1)
            .after_roll(0, 0)
            .after_roll(input, 0);
        if input == 0 {
            b.after_roll(0x11, 0);
        }
        b.finish()?;
        assert_eq!(b.pokerus(Player, 1)?, want);
        Ok(())
    }
    #[test]
    fn crystal_strain_byte_00() -> Result<()> {
        strain(0x00, 0x23)
    }

    #[test]
    fn crystal_strain_byte_01() -> Result<()> {
        strain(0x01, 0x01)
    }

    #[test]
    fn crystal_strain_byte_0f() -> Result<()> {
        strain(0x0f, 0x01)
    }

    #[test]
    fn crystal_strain_byte_10() -> Result<()> {
        strain(0x10, 0x12)
    }

    #[test]
    fn crystal_strain_byte_11() -> Result<()> {
        strain(0x11, 0x23)
    }

    #[test]
    fn crystal_strain_byte_12() -> Result<()> {
        strain(0x12, 0x34)
    }

    #[test]
    fn crystal_strain_byte_13() -> Result<()> {
        strain(0x13, 0x41)
    }

    #[test]
    fn crystal_strain_byte_14() -> Result<()> {
        strain(0x14, 0x52)
    }

    #[test]
    fn crystal_strain_byte_15() -> Result<()> {
        strain(0x15, 0x63)
    }

    #[test]
    fn crystal_strain_byte_16() -> Result<()> {
        strain(0x16, 0x74)
    }

    #[test]
    fn crystal_strain_byte_17() -> Result<()> {
        strain(0x17, 0x81)
    }

    #[test]
    fn crystal_strain_byte_18() -> Result<()> {
        strain(0x18, 0x12)
    }

    #[test]
    fn crystal_strain_byte_ff() -> Result<()> {
        strain(0xff, 0x81)
    }
}
