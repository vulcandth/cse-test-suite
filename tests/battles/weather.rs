use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn condition(movement: Move) -> Weather {
    match movement {
        SUNNY_DAY => Weather::Sun,
        RAIN_DANCE => Weather::Rain,
        SANDSTORM => Weather::Sandstorm,
        HAIL => Weather::Hail,
        SPLASH => Weather::Clear,
        _ => unreachable!(),
    }
}
fn tick(movement: Move, max_hp: u16) -> u16 {
    let divisor = match movement {
        SANDSTORM if crate::GEN == 2 => 8,
        SANDSTORM | HAIL => 16,
        _ => return 0,
    };
    (max_hp / divisor).max(1)
}

mod boosts;
mod damage;
mod defense;
mod duration;
mod freeze;
mod order;
mod power;
mod solar_beam;
mod transition;
gen3_only! { mod weather_ball; }
