use crate::support::{Damage, prelude::*};
use std::cmp::Ordering::{self, Equal, Greater};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(species, [attack]), mon(SNORLAX, [SPLASH]), attack).compare(
        Player,
        item::THICK_CLUB,
        item::NO_ITEM,
        expected,
    )
}
#[test]
fn cubone_deals_more_physical_damage() -> Result<()> {
    check(CUBONE, TACKLE, Greater)
}
#[test]
fn marowak_deals_more_physical_damage() -> Result<()> {
    check(MAROWAK, TACKLE, Greater)
}
#[test]
fn no_bonus_for_eevee() -> Result<()> {
    check(EEVEE, TACKLE, Equal)
}
#[test]
fn no_bonus_for_a_special_attack() -> Result<()> {
    check(MAROWAK, WATER_GUN, Equal)
}
