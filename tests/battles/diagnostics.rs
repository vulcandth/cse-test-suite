//! Bad input must fail before a move consumes PP or advances the game clock.
use crate::support::{
    prelude::*,
    sides::{both_sides, builder, play},
};

fn simple() -> Result<Battle> {
    Battle::new(mon(MEW, [SPLASH, TACKLE, SWIFT]), mon(SNORLAX, [SPLASH]))
}

fn reject(b: &mut Battle, side: Side, action: impl Into<Action>, reason: &str) -> Result<()> {
    let before = *b.state();
    let dots = b.emulator().elapsed_dots();
    let action = action.into();
    let msg = b.check_action(side, action).unwrap_err().to_string();
    assert!(msg.contains(reason), "{msg}");
    assert_eq!(play(b, side, action, SPLASH).unwrap_err().to_string(), msg);
    assert_eq!(b.state(), &before);
    assert_eq!(b.emulator().elapsed_dots(), dots);
    Ok(())
}

fn invalid(side: Side, action: Action, reason: &str) -> Result<()> {
    let mut b = builder(
        side,
        [
            mon(MEW, [SPLASH, TACKLE]).pp(TACKLE, 0),
            mon(EEVEE, [SPLASH]).hp(0),
            egg(TOGEPI, [GROWL]),
        ],
        mon(SNORLAX, [SPLASH]),
    )
    .start()?;
    reject(&mut b, side, action, reason)?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.number, 1);
    assert_eq!(t.after.active(side).pp(TACKLE), 0);
    assert_eq!(t.after.active(side).pp(SPLASH), 39);
    Ok(())
}

both_sides!(
    move_not_in_the_team_fails_before_resolution,
    invalid(THUNDERBOLT.into(), "cannot select THUNDERBOLT")
);
both_sides!(
    zero_pp_rejects_a_selected_move,
    invalid(TACKLE.into(), "no PP left")
);
both_sides!(
    cannot_switch_to_the_active_slot,
    invalid(switch(1), "slot 1 is already active")
);
both_sides!(
    cannot_switch_to_a_fainted_reserve,
    invalid(switch(2), "slot 2 has fainted")
);
both_sides!(
    cannot_switch_to_an_egg,
    invalid(switch(3), "slot 3 is an egg")
);
both_sides!(
    cannot_switch_to_zero,
    invalid(switch(0), "slot 0 outside 1..=3")
);
both_sides!(
    cannot_switch_past_the_party,
    invalid(switch(4), "slot 4 outside 1..=3")
);
both_sides!(unforced_continue, invalid(Continue, "has no forced move"));

fn trapped(side: Side) -> Result<()> {
    let mut b = builder(
        side,
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
        mon(MEW, [MEAN_LOOK, SPLASH]),
    )
    .start()?;
    play(&mut b, side, SPLASH, MEAN_LOOK)?;
    reject(&mut b, side, switch(2), "is trapped")?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.number, 2);
    assert_eq!(t.after.active(side).slot, 1);
    Ok(())
}

both_sides!(mean_look_rejects_a_switch, trapped());

#[test]
fn only_the_opponent_can_choose_automatically() -> Result<()> {
    reject(&mut simple()?, Player, Auto, "only the opponent has AI")
}

#[test]
fn only_the_player_can_select_a_bag_item() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .bag([(item::POTION, 1)])
        .start()?;
    reject(
        &mut b,
        Opponent,
        use_item(item::POTION),
        "only the player can use the Bag",
    )?;
    assert_eq!(b.quantity(item::POTION)?, 1);
    Ok(())
}

#[test]
fn a_wild_battle_cannot_use_tower_rules() {
    let start = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .tower()
        .wild()
        .start();
    assert_eq!(
        start.err().expect("invalid Tower battle").to_string(),
        "Battle Tower requires a trainer"
    );
}

#[test]
fn a_wild_battle_cannot_load_trainer_items() {
    let start = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .trainer(trainer::PRYCE)
        .wild()
        .start();
    assert_eq!(
        start.err().expect("invalid wild trainer").to_string(),
        "wild opponents have no trainer class"
    );
}

fn final_slot(side: Side) -> Result<()> {
    let mut team = vec![mon(EEVEE, [SPLASH]); 6];
    team[5] = mon(RAICHU, [TACKLE])
        .level(31)
        .hp(52)
        .pp(TACKLE, 4)
        .item(item::BERRY);
    let b = builder(side, team, mon(SNORLAX, [SPLASH])).start()?;
    let last = b.party(side, 6)?;
    assert_eq!(
        (
            last.species,
            last.level,
            last.hp,
            last.pp(TACKLE),
            last.item
        ),
        (RAICHU, 31, 52, 4, item::BERRY)
    );
    assert_eq!(b.party(side, 5)?.species, EEVEE);
    assert!(b.party(side, 7).is_err());
    Ok(())
}

both_sides!(can_address_the_sixth_party_slot, final_slot());

mod retry;
mod snapshots;
mod unused;
