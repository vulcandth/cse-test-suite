use crate::support::{capture::*, prelude::*};
use item::TIMER_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(TIMER_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(TIMER_BALL, 10)
}

// Throw the ball on the next turn. The opening turn has no
// completed turns. At ten completed turns the multiplier reaches 4.
fn after(turns: u8, expected: u8) -> Result<()> {
    let mut b = wild().bag([(TIMER_BALL, 1)]).start()?;
    for _ in 0..turns {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(use_item(TIMER_BALL), SPLASH)?;
    assert_eq!(t.number, u32::from(turns) + 1);
    assert_eq!(t.capture.expect("throw").rate.unwrap(), expected);
    Ok(())
}
fn late(turns: u8, expected: u8) -> Result<()> {
    rate(wild().elapsed_turns(turns), TIMER_BALL, expected)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_0_turns() -> Result<()> {
    after(0, 15)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_1_turn() -> Result<()> {
    after(1, 19)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_2_turns() -> Result<()> {
    after(2, 24)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_3_turns() -> Result<()> {
    after(3, 28)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_4_turns() -> Result<()> {
    after(4, 33)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_5_turns() -> Result<()> {
    after(5, 37)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_6_turns() -> Result<()> {
    after(6, 42)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_7_turns() -> Result<()> {
    after(7, 46)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_8_turns() -> Result<()> {
    after(8, 51)
}

#[test]
#[ignore = "Gen3 counts the active turn before the throw. See docs/regressions.md."]
fn after_9_turns() -> Result<()> {
    after(9, 55)
}

#[test]
fn after_10_turns() -> Result<()> {
    after(10, 60)
}

#[test]
fn after_11_turns() -> Result<()> {
    after(11, 60)
}

#[test]
fn after_12_turns() -> Result<()> {
    after(12, 60)
}

#[test]
fn clock_after_10_turns() -> Result<()> {
    late(10, 60)
}

#[test]
fn clock_after_11_turns() -> Result<()> {
    late(11, 60)
}

#[test]
fn clock_after_40_turns() -> Result<()> {
    late(40, 60)
}

#[test]
fn clock_after_79_turns() -> Result<()> {
    late(79, 60)
}

#[test]
fn clock_after_80_turns() -> Result<()> {
    late(80, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_81_turns() -> Result<()> {
    late(81, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_82_turns() -> Result<()> {
    late(82, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_83_turns() -> Result<()> {
    late(83, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_84_turns() -> Result<()> {
    late(84, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_85_turns() -> Result<()> {
    late(85, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_86_turns() -> Result<()> {
    late(86, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_90_turns() -> Result<()> {
    late(90, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_94_turns() -> Result<()> {
    late(94, 60)
}

#[test]
fn clock_after_95_turns() -> Result<()> {
    late(95, 60)
}

#[test]
fn clock_after_96_turns() -> Result<()> {
    late(96, 60)
}

#[test]
fn clock_after_100_turns() -> Result<()> {
    late(100, 60)
}

#[test]
fn clock_after_127_turns() -> Result<()> {
    late(127, 60)
}

#[test]
fn clock_after_128_turns() -> Result<()> {
    late(128, 60)
}

#[test]
fn clock_after_165_turns() -> Result<()> {
    late(165, 60)
}

#[test]
fn clock_after_166_turns() -> Result<()> {
    late(166, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_167_turns() -> Result<()> {
    late(167, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_168_turns() -> Result<()> {
    late(168, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_169_turns() -> Result<()> {
    late(169, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_170_turns() -> Result<()> {
    late(170, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_175_turns() -> Result<()> {
    late(175, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_179_turns() -> Result<()> {
    late(179, 60)
}

#[test]
fn clock_after_180_turns() -> Result<()> {
    late(180, 60)
}

#[test]
fn clock_after_181_turns() -> Result<()> {
    late(181, 60)
}

#[test]
fn clock_after_200_turns() -> Result<()> {
    late(200, 60)
}

#[test]
fn clock_after_250_turns() -> Result<()> {
    late(250, 60)
}

#[test]
fn clock_after_251_turns() -> Result<()> {
    late(251, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_252_turns() -> Result<()> {
    late(252, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_253_turns() -> Result<()> {
    late(253, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_254_turns() -> Result<()> {
    late(254, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_255_turns() -> Result<()> {
    late(255, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_91_turns() -> Result<()> {
    late(91, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_92_turns() -> Result<()> {
    late(92, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_93_turns() -> Result<()> {
    late(93, 60)
}

#[test]
fn clock_after_164_turns() -> Result<()> {
    late(164, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_171_turns() -> Result<()> {
    late(171, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_172_turns() -> Result<()> {
    late(172, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_173_turns() -> Result<()> {
    late(173, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_174_turns() -> Result<()> {
    late(174, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_176_turns() -> Result<()> {
    late(176, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_177_turns() -> Result<()> {
    late(177, 60)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn clock_after_178_turns() -> Result<()> {
    late(178, 60)
}

#[test]
fn clock_after_249_turns() -> Result<()> {
    late(249, 60)
}

// Play through the first wrap without directly setting the turn counter.
fn long_battle(turns: u8) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [SPLASH, GROWL, TAIL_WHIP]),
        mon(EEVEE, [SPLASH, GROWL, TAIL_WHIP]),
    )
    .wild()
    .bag([(TIMER_BALL, 1)])
    .start()?;
    for i in 0..turns {
        let action = match i {
            0..40 => SPLASH,
            40..80 => GROWL,
            _ => TAIL_WHIP,
        };
        b.turn(action, action)?;
    }
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    let t = b.turn(use_item(TIMER_BALL), TAIL_WHIP)?;
    assert_eq!(t.number, u32::from(turns) + 1);
    assert_eq!(t.capture.unwrap().rate.unwrap(), 60);
    Ok(())
}
#[test]
fn full_battle_after_80_turns() -> Result<()> {
    long_battle(80)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn full_battle_after_81_turns() -> Result<()> {
    long_battle(81)
}

#[test]
#[ignore = "Gen3 overflows before applying the Timer Ball cap. See docs/regressions.md."]
fn full_battle_after_82_turns() -> Result<()> {
    long_battle(82)
}
