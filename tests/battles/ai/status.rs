use super::*;

// Offer the status move first. The game must reject that roll if the move has no effect.
fn status(target: Mon, movement: Move, expected: Move) -> Result<()> {
    let mut b = Battle::builder(target, mon(EEVEE, [movement, TACKLE]))
        .trainer(trainer::YOUNGSTER)
        .start()?;
    b.ai_move_rolls([0]);
    decision(&mut b, expected)
}

#[test]
fn avoids_thunder_wave_against_ground() -> Result<()> {
    status(mon(DIGLETT, [SPLASH]), THUNDER_WAVE, TACKLE)
}

#[test]
fn can_paralyze_a_normal_type() -> Result<()> {
    status(mon(EEVEE, [SPLASH]), THUNDER_WAVE, THUNDER_WAVE)
}

#[test]
fn avoids_toxic_against_poison() -> Result<()> {
    status(mon(KOFFING, [SPLASH]), TOXIC, TACKLE)
}

#[test]
fn can_poison_a_normal_type() -> Result<()> {
    status(mon(EEVEE, [SPLASH]), TOXIC, TOXIC)
}

#[test]
fn avoids_a_second_status() -> Result<()> {
    status(player().status(Status::Burn), TOXIC, TACKLE)
}

#[test]
fn can_poison_a_healthy_target() -> Result<()> {
    status(player(), TOXIC, TOXIC)
}

#[test]
fn can_paralyze_an_electric_type_in_these_generations() -> Result<()> {
    status(mon(PIKACHU, [SPLASH]), THUNDER_WAVE, THUNDER_WAVE)
}

#[test]
fn avoids_toxic_against_steel() -> Result<()> {
    status(mon(MAGNEMITE, [SPLASH]), TOXIC, TACKLE)
}

#[test]
fn avoids_nightmare_against_an_awake_target() -> Result<()> {
    status(player(), NIGHTMARE, TACKLE)
}

#[test]
fn avoids_nightmare_against_burn() -> Result<()> {
    status(player().status(Status::Burn), NIGHTMARE, TACKLE)
}

#[test]
fn avoids_nightmare_against_paralysis() -> Result<()> {
    status(player().status(Status::Paralysis), NIGHTMARE, TACKLE)
}

#[test]
fn can_use_nightmare_against_sleep() -> Result<()> {
    status(player().status(Status::Sleep(4)), NIGHTMARE, NIGHTMARE)
}

#[test]
fn can_choose_hypnosis_against_hoothoot() -> Result<()> {
    status(mon(HOOTHOOT, [SPLASH]), HYPNOSIS, HYPNOSIS)
}

fn shield(first: Move, movement: Move, expected: Move) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [SAFEGUARD, SPLASH]),
        mon(EEVEE, [movement, TACKLE]),
    )
    .trainer(trainer::YOUNGSTER)
    .start()?;
    b.turn(first, TACKLE)?;
    assert_eq!(b.player().safeguard > 0, first == SAFEGUARD);
    b.ai_move_rolls([0]);
    decision(&mut b, expected)
}

#[test]
fn avoids_toxic_under_safeguard() -> Result<()> {
    shield(SAFEGUARD, TOXIC, TACKLE)
}
#[test]
fn can_choose_toxic_without_safeguard() -> Result<()> {
    shield(SPLASH, TOXIC, TOXIC)
}

gen3_only! {
    #[test]
    #[ignore = "Youngster scores Will-O-Wisp as a poison move. See docs/regressions.md."]
    fn avoids_a_burn_against_fire() -> Result<()> {
        status(mon(CHARMANDER, [SPLASH]), WILL_O_WISP, TACKLE)
    }

    #[test]
    fn can_choose_will_o_wisp_against_water() -> Result<()> {
        status(mon(SQUIRTLE, [SPLASH]), WILL_O_WISP, WILL_O_WISP)
    }

    #[test]
    #[ignore = "Youngster scores Will-O-Wisp as a poison move. See docs/regressions.md."]
    fn avoids_a_burn_against_a_secondary_fire_type() -> Result<()> {
        status(mon(HOUNDOOM, [SPLASH]), WILL_O_WISP, TACKLE)
    }

    #[test]
    #[ignore = "Youngster scores Will-O-Wisp as a poison move. See docs/regressions.md."]
    fn can_target_a_poison_type_with_will_o_wisp() -> Result<()> {
        status(mon(KOFFING, [SPLASH]), WILL_O_WISP, WILL_O_WISP)
    }

    #[test]
    #[ignore = "Youngster scores Will-O-Wisp as a poison move. See docs/regressions.md."]
    fn can_target_a_secondary_poison_type_with_will_o_wisp() -> Result<()> {
        status(mon(BULBASAUR, [SPLASH]), WILL_O_WISP, WILL_O_WISP)
    }

    #[test]
    fn avoids_a_burn_against_paralysis() -> Result<()> {
        status(player().status(Status::Paralysis), WILL_O_WISP, TACKLE)
    }

    #[test]
    fn avoids_will_o_wisp_under_safeguard() -> Result<()> {
        shield(SAFEGUARD, WILL_O_WISP, TACKLE)
    }

    #[test]
    fn can_choose_will_o_wisp_without_safeguard() -> Result<()> {
        shield(SPLASH, WILL_O_WISP, WILL_O_WISP)
    }
}
