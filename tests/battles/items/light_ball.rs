use crate::support::{Damage, prelude::*};
use std::cmp::Ordering::{self, Equal, Greater};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(mon(species, [attack]), mon(SNORLAX, [SPLASH]), attack)
        .first(Player)
        .compare(Player, item::LIGHT_BALL, item::NO_ITEM, expected)
}

#[test]
fn increases_special_damage_for_pikachu() -> Result<()> {
    check(PIKACHU, THUNDERSHOCK, Greater)
}
#[test]
fn physical_damage_stays_the_same() -> Result<()> {
    check(PIKACHU, TACKLE, Equal)
}
#[test]
fn no_bonus_for_raichu() -> Result<()> {
    check(RAICHU, THUNDERSHOCK, Equal)
}
#[test]
fn no_bonus_for_pichu() -> Result<()> {
    check(PICHU, THUNDERSHOCK, Equal)
}
#[test]
fn raises_special_damage_on_a_critical_hit() -> Result<()> {
    Damage::new(
        mon(PIKACHU, [THUNDERSHOCK]),
        mon(SNORLAX, [SPLASH]),
        THUNDERSHOCK,
    )
    .critical()
    .compare(Player, item::LIGHT_BALL, item::NO_ITEM, Greater)
}
