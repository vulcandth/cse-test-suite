use super::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH, ROAR, TELEPORT]).level(60)
}
fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(30)
}
fn special(kind: WildKind) -> Result<Battle> {
    Battle::builder(lead(), target()).wild_kind(kind).start()
}

#[test]
fn a_trap_blocks_the_run_command() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages.assert_contains("CantEscape");
    Ok(())
}

#[test]
fn a_legendary_encounter_blocks_the_run_command() -> Result<()> {
    let mut b = special(WildKind::Suicune)?;
    let t = b.expect_run_refusal().turn(SPLASH, SPLASH)?;
    t.messages.assert_contains("CantEscape");
    Ok(())
}

#[test]
fn the_same_team_can_leave_a_regular_encounter() -> Result<()> {
    let mut b = Battle::wild(lead(), target())?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_trap_prevents_teleport() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.turn(TELEPORT, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_legendary_encounter_prevents_teleport() -> Result<()> {
    let mut b = special(WildKind::Suicune)?;
    let t = b.turn(TELEPORT, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_trap_prevents_roar() -> Result<()> {
    let mut b = special(WildKind::Trap)?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_legendary_encounter_prevents_roar() -> Result<()> {
    let mut b = special(WildKind::Suicune)?;
    let t = b.turn(ROAR, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_wild_teleport_removes_the_opponent() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(ABRA, [TELEPORT]).level(60))?;
    let t = b.turn(SPLASH, TELEPORT)?;
    assert_eq!(t.after.outcome, Outcome::Fled);
    Ok(())
}

#[test]
fn a_wild_roar_removes_the_player_at_equal_levels() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(ARCANINE, [ROAR]).level(60))?;
    let t = b.turn(SPLASH, ROAR)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

fn wild_exit(side: Side, m: Move, roll: u8, result: Outcome) -> Result<()> {
    let user = mon(ARCANINE, [m]).level(59);
    let target = mon(SNORLAX, [SPLASH]).level(60);
    let mut b = crate::support::sides::builder(side, user, target)
        .wild()
        .start()?;
    // At levels 59 and 60, the first passing value is 15 out of
    // 0..120 on Core. Gen3 phazing uses floor(119 * roll / 256) + 1
    // and first exceeds 60 / 4 on roll 33.
    let label = match (side, m) {
        (Player, TELEPORT) => "BattleCommand_Teleport.loop_player",
        (Opponent, TELEPORT) => "BattleCommand_Teleport.loop_enemy",
        (Player, _) => "BattleCommand_ForceSwitch.random_loop_wild",
        (Opponent, _) => "BattleCommand_ForceSwitch.wild_random_loop_playeristarget",
    };
    if m == TELEPORT && side == Player && crate::GEN == 3 {
        // No level check is required in Generation III.
        b.optional_rolls([roll; 4]);
    } else {
        b.roll_for(label, roll);
    }
    let t = crate::support::sides::play(&mut b, side, m, SPLASH)?;
    assert_eq!(t.after.outcome, result);
    Ok(())
}

#[test]
fn lower_level_player_roar_on_roll_14() -> Result<()> {
    wild_exit(Player, ROAR, 14, Outcome::InProgress)
}

core_only! {
    #[test]
    fn lower_level_player_roar_on_roll_15() -> Result<()> {
        wild_exit(Player, ROAR, 15, Outcome::Fled)
    }
}

gen3_only! {
    #[test]
    #[ignore = "Roar and Whirlwind use the Core random draw. See docs/regressions.md."]
    fn lower_level_player_roar_on_roll_32() -> Result<()> {
        wild_exit(Player, ROAR, 32, Outcome::InProgress)
    }

    #[test]
    fn lower_level_player_roar_on_roll_33() -> Result<()> {
        wild_exit(Player, ROAR, 33, Outcome::Fled)
    }
}

#[test]
fn lower_level_opponent_roar_on_roll_14() -> Result<()> {
    wild_exit(Opponent, ROAR, 14, Outcome::InProgress)
}

core_only! {
    #[test]
    fn lower_level_opponent_roar_on_roll_15() -> Result<()> {
        wild_exit(Opponent, ROAR, 15, Outcome::Escaped)
    }
}

gen3_only! {
    #[test]
    #[ignore = "Roar and Whirlwind use the Core random draw. See docs/regressions.md."]
    fn lower_level_opponent_roar_on_roll_32() -> Result<()> {
        wild_exit(Opponent, ROAR, 32, Outcome::InProgress)
    }

    #[test]
    fn lower_level_opponent_roar_on_roll_33() -> Result<()> {
        wild_exit(Opponent, ROAR, 33, Outcome::Escaped)
    }
}

#[test]
fn lower_level_player_whirlwind_on_roll_14() -> Result<()> {
    wild_exit(Player, WHIRLWIND, 14, Outcome::InProgress)
}

core_only! {
    #[test]
    fn lower_level_player_whirlwind_on_roll_15() -> Result<()> {
        wild_exit(Player, WHIRLWIND, 15, Outcome::Fled)
    }
}

gen3_only! {
    #[test]
    #[ignore = "Roar and Whirlwind use the Core random draw. See docs/regressions.md."]
    fn lower_level_player_whirlwind_on_roll_32() -> Result<()> {
        wild_exit(Player, WHIRLWIND, 32, Outcome::InProgress)
    }

    #[test]
    fn lower_level_player_whirlwind_on_roll_33() -> Result<()> {
        wild_exit(Player, WHIRLWIND, 33, Outcome::Fled)
    }
}

#[test]
fn lower_level_opponent_whirlwind_on_roll_14() -> Result<()> {
    wild_exit(Opponent, WHIRLWIND, 14, Outcome::InProgress)
}

core_only! {
    #[test]
    fn lower_level_opponent_whirlwind_on_roll_15() -> Result<()> {
        wild_exit(Opponent, WHIRLWIND, 15, Outcome::Escaped)
    }
}

gen3_only! {
    #[test]
    #[ignore = "Roar and Whirlwind use the Core random draw. See docs/regressions.md."]
    fn lower_level_opponent_whirlwind_on_roll_32() -> Result<()> {
        wild_exit(Opponent, WHIRLWIND, 32, Outcome::InProgress)
    }

    #[test]
    fn lower_level_opponent_whirlwind_on_roll_33() -> Result<()> {
        wild_exit(Opponent, WHIRLWIND, 33, Outcome::Escaped)
    }
}

gen3_regression! {
    "Teleport still checks the player level. See docs/regressions.md.",
    #[test]
    fn lower_level_player_teleport_on_roll_14() -> Result<()> {
        wild_exit(
            Player,
            TELEPORT,
            14,
            if crate::GEN == 2 {
                Outcome::InProgress
            } else {
                Outcome::Escaped
            },
        )
    }
}

#[test]
fn lower_level_player_teleport_on_roll_15() -> Result<()> {
    wild_exit(Player, TELEPORT, 15, Outcome::Escaped)
}

#[test]
fn lower_level_opponent_teleport_on_roll_14() -> Result<()> {
    wild_exit(Opponent, TELEPORT, 14, Outcome::InProgress)
}

#[test]
fn lower_level_opponent_teleport_on_roll_15() -> Result<()> {
    wild_exit(Opponent, TELEPORT, 15, Outcome::Fled)
}
