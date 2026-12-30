//! Decline the nickname prompt. The default must be the captured
//! species' complete name in the language of these two English builds.
use super::*;
use crate::support::capture::success;

fn check(size: usize, species: Species, name: &str) -> Result<()> {
    let mut b = Battle::builder(vec![lead(); size], mon(species, [SPLASH]))
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    success(&mut b, MASTER_BALL)?;
    b.finish()?;
    let raw = if size == 6 {
        let boxed = b.boxed(1, 1)?.expect("caught member");
        assert_eq!(boxed.species, species);
        boxed.nickname
    } else {
        assert_eq!(b.party(Player, 6)?.species, species);
        b.emulator().read::<11>("wPartyMon6Nickname")?
    };
    let mut expected: Vec<u8> = name
        .chars()
        .map(|c| match c {
            'A'..='Z' => 0x80 + (c as u8 - b'A'),
            '♀' => 0xf5,
            '♂' => 0xef,
            '-' => 0xe3,
            '.' => 0xe8,
            '\'' => 0xe0,
            '2' => 0xf8,
            _ => panic!("unsupported glyph {c}"),
        })
        .collect();
    expected.push(0x50);
    assert_eq!(&raw[..expected.len()], &expected);
    Ok(())
}
#[test]
fn party_mew() -> Result<()> {
    check(5, MEW, "MEW")
}

#[test]
fn boxed_mew() -> Result<()> {
    check(6, MEW, "MEW")
}

#[test]
fn party_charmander() -> Result<()> {
    check(5, CHARMANDER, "CHARMANDER")
}

#[test]
fn boxed_charmander() -> Result<()> {
    check(6, CHARMANDER, "CHARMANDER")
}

#[test]
fn party_feraligatr() -> Result<()> {
    check(5, FERALIGATR, "FERALIGATR")
}

#[test]
fn boxed_feraligatr() -> Result<()> {
    check(6, FERALIGATR, "FERALIGATR")
}

#[test]
fn party_nidoran_f() -> Result<()> {
    check(5, NIDORAN_F, "NIDORAN♀")
}

#[test]
fn boxed_nidoran_f() -> Result<()> {
    check(6, NIDORAN_F, "NIDORAN♀")
}

#[test]
fn party_nidoran_m() -> Result<()> {
    check(5, NIDORAN_M, "NIDORAN♂")
}

#[test]
fn boxed_nidoran_m() -> Result<()> {
    check(6, NIDORAN_M, "NIDORAN♂")
}

#[test]
fn party_farfetch_d() -> Result<()> {
    check(5, FARFETCH_D, "FARFETCH'D")
}

#[test]
fn boxed_farfetch_d() -> Result<()> {
    check(6, FARFETCH_D, "FARFETCH'D")
}

#[test]
fn party_mr_mime() -> Result<()> {
    check(5, MR__MIME, "MR.MIME")
}

#[test]
fn boxed_mr_mime() -> Result<()> {
    check(6, MR__MIME, "MR.MIME")
}

#[test]
fn party_ho_oh() -> Result<()> {
    check(5, HO_OH, "HO-OH")
}

#[test]
fn boxed_ho_oh() -> Result<()> {
    check(6, HO_OH, "HO-OH")
}

#[test]
fn party_porygon2() -> Result<()> {
    check(5, PORYGON2, "PORYGON2")
}

#[test]
fn boxed_porygon2() -> Result<()> {
    check(6, PORYGON2, "PORYGON2")
}

#[test]
fn party_celebi() -> Result<()> {
    check(5, CELEBI, "CELEBI")
}

#[test]
fn boxed_celebi() -> Result<()> {
    check(6, CELEBI, "CELEBI")
}

gen3_only! {
    #[test]
    fn party_torchic() -> Result<()> {
        check(5, TORCHIC, "TORCHIC")
    }

    #[test]
    fn boxed_torchic() -> Result<()> {
        check(6, TORCHIC, "TORCHIC")
    }

    #[test]
    fn party_combusken() -> Result<()> {
        check(5, COMBUSKEN, "COMBUSKEN")
    }

    #[test]
    fn boxed_combusken() -> Result<()> {
        check(6, COMBUSKEN, "COMBUSKEN")
    }

    #[test]
    fn party_blaziken() -> Result<()> {
        check(5, BLAZIKEN, "BLAZIKEN")
    }

    #[test]
    fn boxed_blaziken() -> Result<()> {
        check(6, BLAZIKEN, "BLAZIKEN")
    }

    #[test]
    fn party_deoxys() -> Result<()> {
        check(5, DEOXYS, "DEOXYS")
    }

    #[test]
    fn boxed_deoxys() -> Result<()> {
        check(6, DEOXYS, "DEOXYS")
    }
}
