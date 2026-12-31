use crate::support::{
    prelude::*,
    sides::{battle, both_sides, builder, held, play},
};

mod defense_and_speed;
mod hidden_power;
mod history;
mod metronome;
mod mimic;
mod mirror_move;
mod offense;
gen3_only! { mod printed; }
mod sketch;
gen3_only! { mod taken; }
mod transform;

// A bad PC16 ID can stall GetMoveName before a turn returns. Report the
// invalid slot at that point and propagate all other execution failures.
fn copy_move(
    b: &mut Battle,
    side: Side,
    slot: usize,
    action: Move,
    target: impl Into<Action>,
    expected: Move,
) -> Result<Turn> {
    let result = play(b, side, action, target);
    if let Err(err) = &result
        && err.root_cause().to_string().contains("GetNthString")
    {
        let e = b.emulator();
        let id = e.read::<4>(&side.mon("Moves"))?[slot];
        if id != 0 && id == e.byte("wNamedObjectIndex")? {
            assert_eq!(
                e.move_from_id(id).map_err(|_| id),
                Ok(expected),
                "move name lookup failed: {err:#}"
            );
        }
    }
    let t = result?;
    assert_eq!(t.after.active(side).moves[slot], expected);
    Ok(t)
}

// The target copies a separate model before the move learner comes in.
// The new user does not know Growl and never had to Transform.
fn transformed_target(side: Side, movement: Move, setup: Move, expected: Move) -> Result<()> {
    let model = mon(JOLTEON, [SPLASH, GROWL]);
    let learner = mon(SMEARGLE, [SPLASH, movement]);
    let foe = mon(MEW, [SPLASH, GROWL, TRANSFORM]);
    let mut b = battle(side, [model, learner], foe)?;
    play(&mut b, side, SPLASH, setup)?;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = copy_move(&mut b, side, 1, movement, GROWL, expected)?;
    assert_eq!(t.first, side.other());
    assert_eq!(
        t.before.active(side.other()).transformed(),
        setup == TRANSFORM
    );
    let permanent = if movement == SKETCH { expected } else { MIMIC };
    assert_eq!(b.party(side, 2)?.moves[1], permanent);
    Ok(())
}
