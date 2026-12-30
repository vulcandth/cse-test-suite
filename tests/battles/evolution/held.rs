//! A level alone cannot substitute for trading or using a stone.
//! Trade-only items stay on their holders after a normal knockout.
use super::*;
fn keep(from: Species, item: Item) -> Result<()> {
    level_up(candidate(from, 31).item(item), TimeOfDay::Day, from)
}

#[test]
fn onix_with_metal_coat() -> Result<()> {
    keep(ONIX, item::METAL_COAT)
}

#[test]
fn onix_with_no_item() -> Result<()> {
    keep(ONIX, item::NO_ITEM)
}

#[test]
fn onix_with_leftovers() -> Result<()> {
    keep(ONIX, item::LEFTOVERS)
}

#[test]
fn scyther_with_metal_coat() -> Result<()> {
    keep(SCYTHER, item::METAL_COAT)
}

#[test]
fn scyther_with_no_item() -> Result<()> {
    keep(SCYTHER, item::NO_ITEM)
}

#[test]
fn scyther_with_leftovers() -> Result<()> {
    keep(SCYTHER, item::LEFTOVERS)
}

#[test]
fn slowpoke_with_kings_rock() -> Result<()> {
    keep(SLOWPOKE, item::KINGS_ROCK)
}

#[test]
fn slowpoke_with_no_item() -> Result<()> {
    keep(SLOWPOKE, item::NO_ITEM)
}

#[test]
fn slowpoke_with_leftovers() -> Result<()> {
    keep(SLOWPOKE, item::LEFTOVERS)
}

#[test]
fn poliwhirl_with_kings_rock() -> Result<()> {
    keep(POLIWHIRL, item::KINGS_ROCK)
}

#[test]
fn poliwhirl_with_no_item() -> Result<()> {
    keep(POLIWHIRL, item::NO_ITEM)
}

#[test]
fn poliwhirl_with_leftovers() -> Result<()> {
    keep(POLIWHIRL, item::LEFTOVERS)
}

#[test]
fn seadra_with_dragon_scale() -> Result<()> {
    keep(SEADRA, item::DRAGON_SCALE)
}

#[test]
fn seadra_with_no_item() -> Result<()> {
    keep(SEADRA, item::NO_ITEM)
}

#[test]
fn seadra_with_leftovers() -> Result<()> {
    keep(SEADRA, item::LEFTOVERS)
}

#[test]
fn porygon_with_up_grade() -> Result<()> {
    keep(PORYGON, item::UP_GRADE)
}

#[test]
fn porygon_with_no_item() -> Result<()> {
    keep(PORYGON, item::NO_ITEM)
}

#[test]
fn porygon_with_leftovers() -> Result<()> {
    keep(PORYGON, item::LEFTOVERS)
}

#[test]
fn kadabra_with_everstone() -> Result<()> {
    keep(KADABRA, item::EVERSTONE)
}

#[test]
fn kadabra_with_no_item() -> Result<()> {
    keep(KADABRA, item::NO_ITEM)
}

#[test]
fn kadabra_with_leftovers() -> Result<()> {
    keep(KADABRA, item::LEFTOVERS)
}

#[test]
fn machoke_with_everstone() -> Result<()> {
    keep(MACHOKE, item::EVERSTONE)
}

#[test]
fn machoke_with_no_item() -> Result<()> {
    keep(MACHOKE, item::NO_ITEM)
}

#[test]
fn machoke_with_leftovers() -> Result<()> {
    keep(MACHOKE, item::LEFTOVERS)
}

#[test]
fn graveler_with_everstone() -> Result<()> {
    keep(GRAVELER, item::EVERSTONE)
}

#[test]
fn graveler_with_no_item() -> Result<()> {
    keep(GRAVELER, item::NO_ITEM)
}

#[test]
fn graveler_with_leftovers() -> Result<()> {
    keep(GRAVELER, item::LEFTOVERS)
}

#[test]
fn haunter_with_everstone() -> Result<()> {
    keep(HAUNTER, item::EVERSTONE)
}

#[test]
fn haunter_with_no_item() -> Result<()> {
    keep(HAUNTER, item::NO_ITEM)
}

#[test]
fn haunter_with_leftovers() -> Result<()> {
    keep(HAUNTER, item::LEFTOVERS)
}

#[test]
fn pikachu_holding_thunderstone() -> Result<()> {
    keep(PIKACHU, item::THUNDERSTONE)
}

#[test]
fn nidorina_holding_moon_stone() -> Result<()> {
    keep(NIDORINA, item::MOON_STONE)
}

#[test]
fn nidorino_holding_moon_stone() -> Result<()> {
    keep(NIDORINO, item::MOON_STONE)
}

#[test]
fn clefairy_holding_moon_stone() -> Result<()> {
    keep(CLEFAIRY, item::MOON_STONE)
}

#[test]
fn vulpix_holding_fire_stone() -> Result<()> {
    keep(VULPIX, item::FIRE_STONE)
}

#[test]
fn jigglypuff_holding_moon_stone() -> Result<()> {
    keep(JIGGLYPUFF, item::MOON_STONE)
}

#[test]
fn gloom_holding_leaf_stone() -> Result<()> {
    keep(GLOOM, item::LEAF_STONE)
}

#[test]
fn gloom_holding_sun_stone() -> Result<()> {
    keep(GLOOM, item::SUN_STONE)
}

#[test]
fn growlithe_holding_fire_stone() -> Result<()> {
    keep(GROWLITHE, item::FIRE_STONE)
}

#[test]
fn poliwhirl_holding_water_stone() -> Result<()> {
    keep(POLIWHIRL, item::WATER_STONE)
}

#[test]
fn weepinbell_holding_leaf_stone() -> Result<()> {
    keep(WEEPINBELL, item::LEAF_STONE)
}

#[test]
fn shellder_holding_water_stone() -> Result<()> {
    keep(SHELLDER, item::WATER_STONE)
}

#[test]
fn exeggcute_holding_leaf_stone() -> Result<()> {
    keep(EXEGGCUTE, item::LEAF_STONE)
}

#[test]
fn staryu_holding_water_stone() -> Result<()> {
    keep(STARYU, item::WATER_STONE)
}

#[test]
fn eevee_holding_water_stone() -> Result<()> {
    keep(EEVEE, item::WATER_STONE)
}

#[test]
fn eevee_holding_thunderstone() -> Result<()> {
    keep(EEVEE, item::THUNDERSTONE)
}

#[test]
fn eevee_holding_fire_stone() -> Result<()> {
    keep(EEVEE, item::FIRE_STONE)
}

#[test]
fn sunkern_holding_sun_stone() -> Result<()> {
    keep(SUNKERN, item::SUN_STONE)
}

gen3_only! {
    #[test]
    fn lombre_holding_water_stone() -> Result<()> {
        keep(LOMBRE, item::WATER_STONE)
    }
    #[test]
    fn nuzleaf_holding_leaf_stone() -> Result<()> {
        keep(NUZLEAF, item::LEAF_STONE)
    }
    #[test]
    fn skitty_holding_moon_stone() -> Result<()> {
        keep(SKITTY, item::MOON_STONE)
    }
}
