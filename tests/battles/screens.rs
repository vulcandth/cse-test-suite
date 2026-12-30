use crate::support::{
    prelude::*,
    sides::{battle, both_sides, builder, play},
};

pub(super) fn screen(a: &Active, movement: Move) -> u8 {
    match movement {
        REFLECT => a.reflect,
        LIGHT_SCREEN => a.light_screen,
        SAFEGUARD => a.safeguard,
        MIST => a.mist,
        _ => unreachable!(),
    }
}
gen3_only! { mod brick_break; }
mod damage;
mod duration;
mod mist;
mod safeguard;
mod timing;
