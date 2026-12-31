//! Each required choice should name the input that did not get used.
use super::*;

fn unused(result: Result<Turn>, detail: &str) {
    let msg = result.unwrap_err().to_string();
    assert_eq!(msg, format!("unused required choices or rolls: {detail}"));
}

macro_rules! skipped {
    ($name:ident, $choice:ident($($arg:expr),*), $expected:literal) => {
        #[test]
        fn $name() -> Result<()> {
            let mut b = simple()?;
            unused(b.$choice($($arg),*).turn(SPLASH, SPLASH), $expected);
            Ok(())
        }
    };
}

skipped!(
    an_unused_move_selection_fails_the_turn,
    choose_move(TACKLE),
    "move_choices [TACKLE]"
);
skipped!(
    a_menu_choice_without_a_lesson,
    decline_move(BUBBLE),
    "learning [(BUBBLE, None)]"
);
skipped!(the_offer_never_came, switch_on_offer(2), "offers [Some(2)]");
skipped!(
    the_player_never_fainted,
    escape_on_faint(),
    "use_next [false]"
);
skipped!(
    a_turn_has_no_evolution_offer,
    cancel_evolution(2),
    "cancel_evolutions [2]"
);
skipped!(
    no_overworld_draw_during_a_turn,
    after_roll(32, 46),
    "after_rolls [(32, 46)]"
);
skipped!(no_catch_roll_for_an_attack, catch_roll(55), "catches [55]");
skipped!(
    no_shakes_for_an_attack,
    shake_rolls([85, 95]),
    "shakes [85, 95]"
);
skipped!(no_escape_roll_for_an_attack, escape_roll(31), "escape [31]");
skipped!(no_contest_prompt, replace_entry(), "contest_choice [true]");
skipped!(
    an_explicit_move_does_not_spend_an_ai_choice,
    ai_move_rolls([17]),
    "ai_moves [17]"
);
skipped!(
    no_trainer_switch_draw,
    ai_switch_rolls([2]),
    "ai_switches [2]"
);
skipped!(
    a_speed_tie_roll_is_unused_for_different_speeds,
    speed_tie_roll(28),
    "ties [28]"
);
skipped!(
    an_unused_general_roll,
    rolls([107, 109]),
    "rolls [107, 109]"
);
skipped!(
    a_specific_caller_is_required,
    roll_for("BattleCommand_DamageVariation.loop", 249),
    "named [(\"BattleCommand_DamageVariation.loop\", 249)]"
);

#[test]
fn a_speed_tie_roll_is_unused_for_different_priorities() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [QUICK_ATTACK]), mon(MEW, [SPLASH]))?;
    unused(b.speed_tie_roll(35).turn(QUICK_ATTACK, SPLASH), "ties [35]");
    Ok(())
}

#[test]
fn a_guaranteed_escape_rejects_a_roll() -> Result<()> {
    let mut b = Battle::wild(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))?;
    unused(b.escape_roll(27).turn(Run, SPLASH), "escape [27]");
    Ok(())
}

#[test]
fn the_first_failed_shake_stops_the_checks() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    if crate::GEN == 2 {
        b.catch_roll(255);
    }
    unused(
        b.shake_rolls([255, 19])
            .turn(use_item(item::POKE_BALL), SPLASH),
        "shakes [19]",
    );
    Ok(())
}

fn same_side(side: Side) -> Result<()> {
    let mut b = builder(side, mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH])).start()?;
    b.accuracy_roll(side.other(), 85);
    unused(
        play(&mut b, side, TACKLE, SPLASH),
        &format!("{:?} accuracy [85]", side.other()),
    );
    Ok(())
}

fn passes(side: Side) -> Result<()> {
    let mut b = builder(side, mon(MEW, [SWIFT]), mon(SNORLAX, [SPLASH])).start()?;
    b.accuracy_roll(side, 57);
    unused(
        play(&mut b, side, SWIFT, SPLASH),
        &format!("{side:?} accuracy [57]"),
    );
    Ok(())
}

fn queues(side: Side) -> Result<()> {
    let mut b = simple()?;
    let turn = b
        .send_in(side, 2)
        .critical_roll(side, 31)
        .damage_roll(side, 184)
        .effect_roll(side, 73)
        .optional_rolls([27])
        .optional_roll_for("BattleCommand_DamageVariation.loop", 242)
        .turn(SPLASH, SPLASH);
    unused(
        turn,
        &format!(
            "{side:?} replacements [2], {side:?} critical [31], {side:?} variation [184], {side:?} effects [73]"
        ),
    );
    Ok(())
}

both_sides!(an_accuracy_roll_is_unused_for_swift, passes());
both_sides!(cannot_borrow_the_other_sides_accuracy_roll, same_side());
both_sides!(unused_inputs_exclude_optional_values, queues());

#[test]
fn the_report_only_includes_the_unspent_roll() -> Result<()> {
    let mut b = simple()?;
    unused(
        b.accuracy_roll(Player, 242)
            .accuracy_roll(Player, 91)
            .turn(TACKLE, SPLASH),
        "Player accuracy [91]",
    );
    Ok(())
}

fn victory() -> Result<Battle> {
    let mut b = Battle::wild(
        mon(BULBASAUR, [DRAGON_RAGE]).level(15).xp_to_next(1),
        mon(MAGIKARP, [SPLASH]).level(5).hp(1),
    )?;
    assert_eq!(b.turn(DRAGON_RAGE, SPLASH)?.after.outcome, Outcome::Won);
    Ok(b)
}

fn pending(slots: &[u8], remaining: u8) -> Result<()> {
    let mut b = victory()?;
    for &slot in slots {
        b.cancel_evolution(slot);
    }
    let msg = b.finish().unwrap_err().to_string();
    assert_eq!(
        msg,
        format!("unused required choices or rolls: cancel_evolutions [{remaining}]")
    );
    Ok(())
}

#[test]
fn a_different_slot_cannot_use_the_cancellation() -> Result<()> {
    pending(&[2], 2)
}

#[test]
fn a_second_cancellation_requires_a_second_evolution() -> Result<()> {
    pending(&[1, 1], 1)
}
