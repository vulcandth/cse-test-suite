use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};

const DURATION: &str = "BattleCommand_SleepTarget.random_loop";
const EFFECT: &str = "BattleCommand_EffectChance.got_move_chance";

// Keep a target frozen until we explicitly ask for a thaw.
fn frozen(b: &mut Battle, side: Side, roll: u8) -> &mut Battle {
    b.optional_roll_for(
        match side {
            Player => "HandleDefrost.do_player_turn",
            Opponent => "HandleDefrost.do_enemy_turn",
        },
        roll,
    )
}

const CONFUSE: &str = "BattleCommand_FinishConfusingTarget.got_confuse_count";

fn gender(member: Mon, female: bool) -> Mon {
    if crate::GEN == 3 {
        member.female(female)
    } else if female {
        member.dvs([7, 0, 15, 15, 15, 15])
    } else {
        member
    }
}

mod attraction;
mod confusion;
mod cures;
mod damage;
mod existing;
mod flinch;
mod late_flinch;
mod order;
mod rest;
mod self_damage;
mod sleep;
mod sleep_talk;
mod survival;
mod thaw;
