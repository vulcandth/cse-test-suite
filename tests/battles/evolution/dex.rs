use super::*;
fn flags(from: Species, level: u8, to: Species, cancel: bool) -> Result<()> {
    let mut b = gain(candidate(from, level), TimeOfDay::Day)?;
    assert!(!b.seen(to)? && !b.caught(to)?);
    if cancel {
        b.cancel_evolution(1);
    }
    b.finish()?;
    assert_eq!(b.seen(to)?, !cancel);
    assert_eq!(b.caught(to)?, !cancel);
    Ok(())
}

#[test]
fn ivysaur_cancelled() -> Result<()> {
    flags(BULBASAUR, 16, IVYSAUR, true)
}

#[test]
fn ivysaur_registered() -> Result<()> {
    flags(BULBASAUR, 16, IVYSAUR, false)
}

#[test]
fn croconaw_cancelled() -> Result<()> {
    flags(TOTODILE, 18, CROCONAW, true)
}

#[test]
fn croconaw_registered() -> Result<()> {
    flags(TOTODILE, 18, CROCONAW, false)
}

gen3_only! {
    #[test]
    fn combusken_cancelled() -> Result<()> {
        flags(TORCHIC, 16, COMBUSKEN, true)
    }
    #[test]
    fn combusken_registered() -> Result<()> {
        flags(TORCHIC, 16, COMBUSKEN, false)
    }
    #[test]
    fn blaziken_cancelled() -> Result<()> {
        flags(COMBUSKEN, 36, BLAZIKEN, true)
    }
    #[test]
    fn blaziken_registered() -> Result<()> {
        flags(COMBUSKEN, 36, BLAZIKEN, false)
    }
    #[test]
    fn ninjask_cancelled() -> Result<()> {
        flags(NINCADA, 20, NINJASK, true)
    }
    #[test]
    fn ninjask_registered() -> Result<()> {
        flags(NINCADA, 20, NINJASK, false)
    }
    #[test]
    fn shedinja_cancelled() -> Result<()> {
        flags(NINCADA, 20, SHEDINJA, true)
    }
    #[test]
    fn shedinja_registered() -> Result<()> {
        flags(NINCADA, 20, SHEDINJA, false)
    }
    #[test]
    fn shelgon_cancelled() -> Result<()> {
        flags(BAGON, 30, SHELGON, true)
    }
    #[test]
    fn shelgon_registered() -> Result<()> {
        flags(BAGON, 30, SHELGON, false)
    }
}
