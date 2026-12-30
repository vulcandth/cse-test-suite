use super::*;
use TimeOfDay::{Day, Evening, Morning, Night};

fn threshold(from: Species, friendship: u8, time: TimeOfDay, to: Species) -> Result<()> {
    let mut b = gain(candidate(from, 31).happiness(friendship - 2), time)?;
    assert_eq!(b.happiness(Player, 1)?, friendship);
    b.finish()?;
    check(&b, 1, to)
}

#[test]
fn golbat_at_219_morning() -> Result<()> {
    threshold(GOLBAT, 219, Morning, GOLBAT)
}

#[test]
fn golbat_at_220_morning() -> Result<()> {
    threshold(GOLBAT, 220, Morning, CROBAT)
}

#[test]
fn golbat_at_219_day() -> Result<()> {
    threshold(GOLBAT, 219, Day, GOLBAT)
}

#[test]
fn golbat_at_220_day() -> Result<()> {
    threshold(GOLBAT, 220, Day, CROBAT)
}

#[test]
fn golbat_at_219_evening() -> Result<()> {
    threshold(GOLBAT, 219, Evening, GOLBAT)
}

#[test]
fn golbat_at_220_evening() -> Result<()> {
    threshold(GOLBAT, 220, Evening, CROBAT)
}

#[test]
fn golbat_at_219_night() -> Result<()> {
    threshold(GOLBAT, 219, Night, GOLBAT)
}

#[test]
fn golbat_at_220_night() -> Result<()> {
    threshold(GOLBAT, 220, Night, CROBAT)
}

#[test]
fn chansey_at_219_morning() -> Result<()> {
    threshold(CHANSEY, 219, Morning, CHANSEY)
}

#[test]
fn chansey_at_220_morning() -> Result<()> {
    threshold(CHANSEY, 220, Morning, BLISSEY)
}

#[test]
fn chansey_at_219_day() -> Result<()> {
    threshold(CHANSEY, 219, Day, CHANSEY)
}

#[test]
fn chansey_at_220_day() -> Result<()> {
    threshold(CHANSEY, 220, Day, BLISSEY)
}

#[test]
fn chansey_at_219_evening() -> Result<()> {
    threshold(CHANSEY, 219, Evening, CHANSEY)
}

#[test]
fn chansey_at_220_evening() -> Result<()> {
    threshold(CHANSEY, 220, Evening, BLISSEY)
}

#[test]
fn chansey_at_219_night() -> Result<()> {
    threshold(CHANSEY, 219, Night, CHANSEY)
}

#[test]
fn chansey_at_220_night() -> Result<()> {
    threshold(CHANSEY, 220, Night, BLISSEY)
}

#[test]
fn pichu_at_219_morning() -> Result<()> {
    threshold(PICHU, 219, Morning, PICHU)
}

#[test]
fn pichu_at_220_morning() -> Result<()> {
    threshold(PICHU, 220, Morning, PIKACHU)
}

#[test]
fn pichu_at_219_day() -> Result<()> {
    threshold(PICHU, 219, Day, PICHU)
}

#[test]
fn pichu_at_220_day() -> Result<()> {
    threshold(PICHU, 220, Day, PIKACHU)
}

#[test]
fn pichu_at_219_evening() -> Result<()> {
    threshold(PICHU, 219, Evening, PICHU)
}

#[test]
fn pichu_at_220_evening() -> Result<()> {
    threshold(PICHU, 220, Evening, PIKACHU)
}

#[test]
fn pichu_at_219_night() -> Result<()> {
    threshold(PICHU, 219, Night, PICHU)
}

#[test]
fn pichu_at_220_night() -> Result<()> {
    threshold(PICHU, 220, Night, PIKACHU)
}

#[test]
fn cleffa_at_219_morning() -> Result<()> {
    threshold(CLEFFA, 219, Morning, CLEFFA)
}

#[test]
fn cleffa_at_220_morning() -> Result<()> {
    threshold(CLEFFA, 220, Morning, CLEFAIRY)
}

#[test]
fn cleffa_at_219_day() -> Result<()> {
    threshold(CLEFFA, 219, Day, CLEFFA)
}

#[test]
fn cleffa_at_220_day() -> Result<()> {
    threshold(CLEFFA, 220, Day, CLEFAIRY)
}

#[test]
fn cleffa_at_219_evening() -> Result<()> {
    threshold(CLEFFA, 219, Evening, CLEFFA)
}

#[test]
fn cleffa_at_220_evening() -> Result<()> {
    threshold(CLEFFA, 220, Evening, CLEFAIRY)
}

#[test]
fn cleffa_at_219_night() -> Result<()> {
    threshold(CLEFFA, 219, Night, CLEFFA)
}

#[test]
fn cleffa_at_220_night() -> Result<()> {
    threshold(CLEFFA, 220, Night, CLEFAIRY)
}

#[test]
fn igglybuff_at_219_morning() -> Result<()> {
    threshold(IGGLYBUFF, 219, Morning, IGGLYBUFF)
}

#[test]
fn igglybuff_at_220_morning() -> Result<()> {
    threshold(IGGLYBUFF, 220, Morning, JIGGLYPUFF)
}

#[test]
fn igglybuff_at_219_day() -> Result<()> {
    threshold(IGGLYBUFF, 219, Day, IGGLYBUFF)
}

#[test]
fn igglybuff_at_220_day() -> Result<()> {
    threshold(IGGLYBUFF, 220, Day, JIGGLYPUFF)
}

#[test]
fn igglybuff_at_219_evening() -> Result<()> {
    threshold(IGGLYBUFF, 219, Evening, IGGLYBUFF)
}

#[test]
fn igglybuff_at_220_evening() -> Result<()> {
    threshold(IGGLYBUFF, 220, Evening, JIGGLYPUFF)
}

#[test]
fn igglybuff_at_219_night() -> Result<()> {
    threshold(IGGLYBUFF, 219, Night, IGGLYBUFF)
}

#[test]
fn igglybuff_at_220_night() -> Result<()> {
    threshold(IGGLYBUFF, 220, Night, JIGGLYPUFF)
}

#[test]
fn togepi_at_219_morning() -> Result<()> {
    threshold(TOGEPI, 219, Morning, TOGEPI)
}

#[test]
fn togepi_at_220_morning() -> Result<()> {
    threshold(TOGEPI, 220, Morning, TOGETIC)
}

#[test]
fn togepi_at_219_day() -> Result<()> {
    threshold(TOGEPI, 219, Day, TOGEPI)
}

#[test]
fn togepi_at_220_day() -> Result<()> {
    threshold(TOGEPI, 220, Day, TOGETIC)
}

#[test]
fn togepi_at_219_evening() -> Result<()> {
    threshold(TOGEPI, 219, Evening, TOGEPI)
}

#[test]
fn togepi_at_220_evening() -> Result<()> {
    threshold(TOGEPI, 220, Evening, TOGETIC)
}

#[test]
fn togepi_at_219_night() -> Result<()> {
    threshold(TOGEPI, 219, Night, TOGEPI)
}

#[test]
fn togepi_at_220_night() -> Result<()> {
    threshold(TOGEPI, 220, Night, TOGETIC)
}

#[test]
fn eevee_at_219_morning() -> Result<()> {
    threshold(EEVEE, 219, Morning, EEVEE)
}

#[test]
fn eevee_at_220_morning() -> Result<()> {
    threshold(EEVEE, 220, Morning, ESPEON)
}

#[test]
fn eevee_at_219_day() -> Result<()> {
    threshold(EEVEE, 219, Day, EEVEE)
}

#[test]
fn eevee_at_220_day() -> Result<()> {
    threshold(EEVEE, 220, Day, ESPEON)
}

#[test]
fn eevee_at_219_evening() -> Result<()> {
    threshold(EEVEE, 219, Evening, EEVEE)
}

gen3_regression! {
    "Eevee takes the daytime evolution in the evening and at night. See docs/regressions.md.",
    #[test]
    fn eevee_at_220_evening() -> Result<()> {
        threshold(EEVEE, 220, Evening, UMBREON)
    }
}

#[test]
fn eevee_at_219_night() -> Result<()> {
    threshold(EEVEE, 219, Night, EEVEE)
}

gen3_regression! {
    "Eevee takes the daytime evolution in the evening and at night. See docs/regressions.md.",
    #[test]
    fn eevee_at_220_night() -> Result<()> {
        threshold(EEVEE, 220, Night, UMBREON)
    }
}

gen3_only! {
    #[test]
    fn azurill_at_219_morning() -> Result<()> {
        threshold(AZURILL, 219, Morning, AZURILL)
    }

    #[test]
    fn azurill_at_220_morning() -> Result<()> {
        threshold(AZURILL, 220, Morning, MARILL)
    }

    #[test]
    fn azurill_at_219_day() -> Result<()> {
        threshold(AZURILL, 219, Day, AZURILL)
    }

    #[test]
    fn azurill_at_220_day() -> Result<()> {
        threshold(AZURILL, 220, Day, MARILL)
    }

    #[test]
    fn azurill_at_219_evening() -> Result<()> {
        threshold(AZURILL, 219, Evening, AZURILL)
    }

    #[test]
    fn azurill_at_220_evening() -> Result<()> {
        threshold(AZURILL, 220, Evening, MARILL)
    }

    #[test]
    fn azurill_at_219_night() -> Result<()> {
        threshold(AZURILL, 219, Night, AZURILL)
    }

    #[test]
    fn azurill_at_220_night() -> Result<()> {
        threshold(AZURILL, 220, Night, MARILL)
    }
}
