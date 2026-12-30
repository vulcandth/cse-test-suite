//! Core uses two bits from each DV. Gen3 stores the form itself.
use super::*;

fn glyph(form: u8, upper: bool) -> Mon {
    let foe = mon(UNOWN, [HIDDEN_POWER]).level(5);
    if crate::GEN == 3 {
        return foe.form(form);
    }
    // Select the first or last value in a letter's ten-value bin.
    // Only six values fit in the final bin.
    let value = ((form - 1) * 10).saturating_add(if upper { 9 } else { 0 });
    let dv = |shift: u8| ((value >> shift) & 3) << 1;
    foe.dvs([0, dv(6), dv(4), dv(2), dv(0), dv(0)])
}

fn seen(size: usize, form: u8, upper: bool, previous: &[u8], take: bool) -> Result<()> {
    let mut b = Battle::builder(vec![lead(); size], glyph(form, upper))
        .wild()
        .pokedex()
        .unown_forms(previous.iter().copied())
        .bag([(MASTER_BALL, 1), (POKE_BALL, 1)])
        .start()?;
    assert_eq!(b.unown_dex()?, previous);
    assert_eq!(b.caught(UNOWN)?, !previous.is_empty());
    let t = b.turn(
        use_item(if take { MASTER_BALL } else { POKE_BALL }),
        HIDDEN_POWER,
    )?;
    if take {
        assert_eq!(t.after.outcome, Outcome::Caught);
        b.finish()?;
        let m = if size == 6 {
            b.boxed(1, 1)?.expect("boxed Unown").member
        } else {
            b.party(Player, 6)?
        };
        assert_eq!(m.species, UNOWN);
        if crate::GEN == 3 {
            assert_eq!(m.form, form);
        }
    } else {
        assert_eq!(t.after.outcome, Outcome::InProgress);
    }
    let mut expected = previous.to_vec();
    if take && !expected.contains(&form) {
        expected.push(form);
    }
    assert_eq!(b.unown_dex()?, expected);
    assert_eq!(b.caught(UNOWN)?, !expected.is_empty());
    assert_eq!(
        b.emulator().byte("wFirstUnownSeen")?,
        previous.first().copied().unwrap_or(form)
    );
    Ok(())
}

macro_rules! letter {
    ($name:ident,$form:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn party() -> Result<()> {
                seen(5, $form, false, &[], true)
            }
            #[test]
            fn boxed() -> Result<()> {
                seen(6, $form, false, &[], true)
            }
            #[test]
            fn repeat() -> Result<()> {
                seen(5, $form, false, &[$form], true)
            }
            #[test]
            fn failed_throw() -> Result<()> {
                seen(5, $form, false, &[], false)
            }
        }
    };
}
letter!(a, 1);
letter!(b, 2);
letter!(c, 3);
letter!(d, 4);
letter!(e, 5);
letter!(f, 6);
letter!(g, 7);
letter!(h, 8);
letter!(i, 9);
letter!(j, 10);
letter!(k, 11);
letter!(l, 12);
letter!(m, 13);
letter!(n, 14);
letter!(o, 15);
letter!(p, 16);
letter!(q, 17);
letter!(r, 18);
letter!(s, 19);
letter!(t, 20);
letter!(u, 21);
letter!(v, 22);
letter!(w, 23);
letter!(x, 24);
letter!(y, 25);
letter!(z, 26);
gen3_only! {
    letter!(exclamation, 27);
    letter!(question, 28);
}
core_only! {
    #[test]
    fn last_value_of_a() -> Result<()> {
        seen(5, 1, true, &[], true)
    }

    #[test]
    fn last_value_of_b() -> Result<()> {
        seen(5, 2, true, &[], true)
    }

    #[test]
    fn last_value_of_c() -> Result<()> {
        seen(5, 3, true, &[], true)
    }

    #[test]
    fn last_value_of_d() -> Result<()> {
        seen(5, 4, true, &[], true)
    }

    #[test]
    fn last_value_of_e() -> Result<()> {
        seen(5, 5, true, &[], true)
    }

    #[test]
    fn last_value_of_f() -> Result<()> {
        seen(5, 6, true, &[], true)
    }

    #[test]
    fn last_value_of_g() -> Result<()> {
        seen(5, 7, true, &[], true)
    }

    #[test]
    fn last_value_of_h() -> Result<()> {
        seen(5, 8, true, &[], true)
    }

    #[test]
    fn last_value_of_i() -> Result<()> {
        seen(5, 9, true, &[], true)
    }

    #[test]
    fn last_value_of_j() -> Result<()> {
        seen(5, 10, true, &[], true)
    }

    #[test]
    fn last_value_of_k() -> Result<()> {
        seen(5, 11, true, &[], true)
    }

    #[test]
    fn last_value_of_l() -> Result<()> {
        seen(5, 12, true, &[], true)
    }

    #[test]
    fn last_value_of_m() -> Result<()> {
        seen(5, 13, true, &[], true)
    }

    #[test]
    fn last_value_of_n() -> Result<()> {
        seen(5, 14, true, &[], true)
    }

    #[test]
    fn last_value_of_o() -> Result<()> {
        seen(5, 15, true, &[], true)
    }

    #[test]
    fn last_value_of_p() -> Result<()> {
        seen(5, 16, true, &[], true)
    }

    #[test]
    fn last_value_of_q() -> Result<()> {
        seen(5, 17, true, &[], true)
    }

    #[test]
    fn last_value_of_r() -> Result<()> {
        seen(5, 18, true, &[], true)
    }

    #[test]
    fn last_value_of_s() -> Result<()> {
        seen(5, 19, true, &[], true)
    }

    #[test]
    fn last_value_of_t() -> Result<()> {
        seen(5, 20, true, &[], true)
    }

    #[test]
    fn last_value_of_u() -> Result<()> {
        seen(5, 21, true, &[], true)
    }

    #[test]
    fn last_value_of_v() -> Result<()> {
        seen(5, 22, true, &[], true)
    }

    #[test]
    fn last_value_of_w() -> Result<()> {
        seen(5, 23, true, &[], true)
    }

    #[test]
    fn last_value_of_x() -> Result<()> {
        seen(5, 24, true, &[], true)
    }

    #[test]
    fn last_value_of_y() -> Result<()> {
        seen(5, 25, true, &[], true)
    }

    #[test]
    fn last_value_of_z() -> Result<()> {
        seen(5, 26, true, &[], true)
    }
}
#[test]
fn party_add_entry_8() -> Result<()> {
    seen(5, 8, false, &(1..8).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_add_entry_9() -> Result<()> {
    seen(5, 9, false, &(1..9).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_add_entry_16() -> Result<()> {
    seen(5, 16, false, &(1..16).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_add_entry_17() -> Result<()> {
    seen(5, 17, false, &(1..17).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_add_entry_25() -> Result<()> {
    seen(5, 25, false, &(1..25).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_add_entry_26() -> Result<()> {
    seen(5, 26, false, &(1..26).rev().collect::<Vec<_>>(), true)
}

#[test]
fn party_repeat_the_first_in_a_full_list() -> Result<()> {
    seen(
        5,
        1,
        false,
        &(1..=if crate::GEN == 2 { 26 } else { 28 }).collect::<Vec<_>>(),
        true,
    )
}

#[test]
fn party_repeat_a_middle_entry() -> Result<()> {
    seen(5, 4, false, &[24, 4, 9, 1], true)
}

#[test]
fn party_append_in_capture_order() -> Result<()> {
    seen(5, 3, false, &[24, 4, 9, 1], true)
}

#[test]
fn box_add_entry_8() -> Result<()> {
    seen(6, 8, false, &(1..8).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_add_entry_9() -> Result<()> {
    seen(6, 9, false, &(1..9).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_add_entry_16() -> Result<()> {
    seen(6, 16, false, &(1..16).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_add_entry_17() -> Result<()> {
    seen(6, 17, false, &(1..17).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_add_entry_25() -> Result<()> {
    seen(6, 25, false, &(1..25).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_add_entry_26() -> Result<()> {
    seen(6, 26, false, &(1..26).rev().collect::<Vec<_>>(), true)
}

#[test]
fn box_repeat_the_first_in_a_full_list() -> Result<()> {
    seen(
        6,
        1,
        false,
        &(1..=if crate::GEN == 2 { 26 } else { 28 }).collect::<Vec<_>>(),
        true,
    )
}

#[test]
fn box_repeat_a_middle_entry() -> Result<()> {
    seen(6, 4, false, &[24, 4, 9, 1], true)
}

#[test]
fn box_append_in_capture_order() -> Result<()> {
    seen(6, 3, false, &[24, 4, 9, 1], true)
}

gen3_only! {
    #[test]
    fn party_add_entry_27() -> Result<()> {
        seen(5, 27, false, &(1..27).rev().collect::<Vec<_>>(), true)
    }

    #[test]
    fn party_add_entry_28() -> Result<()> {
        seen(5, 28, false, &(1..28).rev().collect::<Vec<_>>(), true)
    }

    #[test]
    fn box_add_entry_27() -> Result<()> {
        seen(6, 27, false, &(1..27).rev().collect::<Vec<_>>(), true)
    }

    #[test]
    fn box_add_entry_28() -> Result<()> {
        seen(6, 28, false, &(1..28).rev().collect::<Vec<_>>(), true)
    }
}
