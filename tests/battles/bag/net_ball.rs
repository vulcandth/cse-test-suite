use crate::support::{capture::*, prelude::*};
use item::NET_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(NET_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(NET_BALL, 6)
}

#[test]
fn water_squirtle() -> Result<()> {
    target(SQUIRTLE, NET_BALL, 52)
}

#[test]
fn water_poliwhirl() -> Result<()> {
    target(POLIWHIRL, NET_BALL, 140)
}

#[test]
fn water_gyarados() -> Result<()> {
    target(GYARADOS, NET_BALL, 52)
}

#[test]
fn water_mudkip() -> Result<()> {
    target(MUDKIP, NET_BALL, 52)
}

#[test]
fn water_wingull() -> Result<()> {
    target(WINGULL, NET_BALL, 221)
}

#[test]
fn water_omanyte() -> Result<()> {
    target(OMANYTE, NET_BALL, 52)
}

#[test]
fn water_kabuto() -> Result<()> {
    target(KABUTO, NET_BALL, 52)
}

#[test]
fn water_ludicolo() -> Result<()> {
    target(LUDICOLO, NET_BALL, 52)
}

#[test]
fn bug_scyther() -> Result<()> {
    target(SCYTHER, NET_BALL, 52)
}

#[test]
fn bug_pinsir() -> Result<()> {
    target(PINSIR, NET_BALL, 52)
}

#[test]
fn bug_heracross() -> Result<()> {
    target(HERACROSS, NET_BALL, 52)
}

#[test]
fn bug_shuckle() -> Result<()> {
    target(SHUCKLE, NET_BALL, 221)
}

#[test]
fn bug_pineco() -> Result<()> {
    target(PINECO, NET_BALL, 221)
}

#[test]
fn bug_surskit() -> Result<()> {
    target(SURSKIT, NET_BALL, 233)
}

#[test]
fn bug_volbeat() -> Result<()> {
    target(VOLBEAT, NET_BALL, 175)
}

#[test]
fn bug_wurmple() -> Result<()> {
    target(WURMPLE, NET_BALL, 255)
}

#[test]
fn other_eevee() -> Result<()> {
    target(EEVEE, NET_BALL, 15)
}

#[test]
fn other_mew() -> Result<()> {
    target(MEW, NET_BALL, 15)
}

#[test]
fn other_torchic() -> Result<()> {
    target(TORCHIC, NET_BALL, 15)
}

#[test]
fn other_combusken() -> Result<()> {
    target(COMBUSKEN, NET_BALL, 15)
}

#[test]
fn other_deoxys() -> Result<()> {
    target(DEOXYS, NET_BALL, 1)
}

#[test]
fn other_flygon() -> Result<()> {
    target(FLYGON, NET_BALL, 15)
}
