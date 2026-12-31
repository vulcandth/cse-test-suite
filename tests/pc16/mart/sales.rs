use super::*;

fn special(name: &str, expected: &[(Item, u32)]) -> Result<()> {
    let mut b = machine()?;
    let list = Rom::configured(PROFILE)?.symbol(name)?;
    pointer(&mut b, list.bank, list.address)?;
    b.call("ReadMart")?;
    stock(&b, expected)?;
    if name.starts_with("Rooftop") {
        for (i, &(_, value)) in expected.iter().enumerate() {
            b.set("wMartItemID", i as u8)?;
            let cpu = b.call("RooftopSaleAskPurchaseQuantity.GetSalePrice")?;
            assert_eq!(u32::from(u16::from_be_bytes([cpu.d, cpu.e])), value);
        }
    }
    Ok(())
}

#[test]
fn bargain_shop() -> Result<()> {
    special(
        "BargainShopData",
        &[
            (NUGGET, 4500),
            (PEARL, 650),
            (BIG_PEARL, 3500),
            (STARDUST, 900),
            (STAR_PIECE, 4600),
        ],
    )
}

#[test]
fn rooftop_before_the_hall_of_fame() -> Result<()> {
    special(
        "RooftopSaleMart1",
        &[
            (POKE_BALL, 150),
            (GREAT_BALL, 500),
            (SUPER_POTION, 500),
            (FULL_HEAL, 500),
            (REVIVE, 1200),
        ],
    )
}

#[test]
fn rooftop_after_the_hall_of_fame() -> Result<()> {
    special(
        "RooftopSaleMart2",
        &[
            (HYPER_POTION, 1000),
            (FULL_RESTORE, 2000),
            (FULL_HEAL, 500),
            (ULTRA_BALL, 1000),
            (PROTEIN, 7800),
        ],
    )
}
