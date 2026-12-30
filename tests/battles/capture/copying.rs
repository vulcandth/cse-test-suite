//! A capture ends Transform and Mimic. Sketch changes the original moveset.
use super::*;
use item::METAL_COAT;

fn catch(b: &mut Battle, size: usize, choice: Move) -> Result<Member> {
    let t = b.turn(use_item(MASTER_BALL), choice)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    b.finish()?;
    if size == 6 {
        Ok(b.boxed(1, 1)?.expect("caught member").member)
    } else {
        b.party(Player, (size + 1) as u8)
    }
}

fn transformed(
    size: usize,
    foe: Species,
    lead: Species,
    use_move: bool,
) -> Result<(Battle, Member)> {
    let other = if foe == DITTO {
        mon(foe, [TRANSFORM])
    } else {
        mon(foe, [POUND, TRANSFORM])
    };
    let other = other.level(10).item(METAL_COAT).hp(12);
    let mut b = Battle::builder(vec![mon(lead, [SPLASH, TACKLE]); size], other)
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    let choice = if use_move {
        b.turn(SPLASH, TRANSFORM)?;
        assert_eq!(b.opponent().species, lead);
        assert_eq!(b.opponent().moves, [SPLASH, TACKLE, NO_MOVE, NO_MOVE]);
        SPLASH
    } else {
        TRANSFORM
    };
    let mon = catch(&mut b, size, choice)?;
    Ok((b, mon))
}

fn identity(size: usize, foe: Species, lead: Species, action: bool) -> Result<()> {
    let (b, m) = transformed(size, foe, lead, action)?;
    assert_eq!(m.species, foe);
    assert_eq!(m.level, 10);
    assert_eq!(m.item, METAL_COAT);
    assert_eq!(m.hp, if size == 6 { m.max_hp } else { 12 });
    assert!(b.caught(foe)?);
    assert!(!b.caught(lead)?);
    Ok(())
}

fn moves(size: usize, foe: Species, action: bool) -> Result<()> {
    let (_, m) = transformed(size, foe, JOLTEON, action)?;
    let expected = if foe == DITTO {
        [TRANSFORM, NO_MOVE, NO_MOVE, NO_MOVE]
    } else {
        [POUND, TRANSFORM, NO_MOVE, NO_MOVE]
    };
    assert_eq!(m.moves, expected);
    assert_eq!(m.pp_up_counts, [0; 4]);
    Ok(())
}

fn uses(size: usize, foe: Species, action: bool) -> Result<()> {
    let (_, m) = transformed(size, foe, JOLTEON, action)?;
    // Generation II replenishes Transform on a successful copy.
    assert_eq!(
        m.pp(TRANSFORM),
        if crate::GEN == 3 && size < 6 && action {
            9
        } else {
            10
        }
    );
    Ok(())
}

fn pp(size: usize, slot: usize, turns: u8) -> Result<()> {
    let mut list = [GROWL, TAIL_WHIP, HARDEN, SPLASH];
    list.swap(slot, 3);
    let mut b = Battle::builder(vec![lead(); size], mon(EEVEE, list))
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    for _ in 0..turns {
        b.turn(SPLASH, SPLASH)?;
    }
    assert_eq!(b.opponent().pp(SPLASH), 40 - turns);
    let m = catch(&mut b, size, SPLASH)?;
    assert_eq!(m.moves, list);
    assert_eq!(m.pp(SPLASH), if size == 6 { 40 } else { 40 - turns });
    Ok(())
}
fn copied(size: usize, action: Move, used: Move) -> Result<()> {
    let mut b = Battle::builder(
        vec![mon(JOLTEON, [GROWL, SPLASH]); size],
        mon(SMEARGLE, [TACKLE, action, TAIL_WHIP, SPLASH]).pp(TACKLE, 9),
    )
    .wild()
    .bag([(MASTER_BALL, 1)])
    .start()?;
    let t = b.turn(GROWL, used)?;
    assert_eq!(t.first, Player);
    let caught = catch(&mut b, size, SPLASH)?;
    let expected = if used == SKETCH { GROWL } else { action };
    assert_eq!(caught.moves, [TACKLE, expected, TAIL_WHIP, SPLASH]);
    assert_eq!(caught.pp(TACKLE), if size == 6 { 35 } else { 9 });
    assert_eq!(
        caught.pp(expected),
        if expected == GROWL {
            40
        } else if expected == SKETCH {
            1
        } else if size == 6 || used != MIMIC {
            10
        } else {
            9
        }
    );
    Ok(())
}
#[test]
fn party_ditto_identity_before_transform() -> Result<()> {
    identity(5, DITTO, JOLTEON, false)
}

#[test]
fn party_ditto_moves_before_transform() -> Result<()> {
    moves(5, DITTO, false)
}

#[test]
fn party_ditto_uses_before_transform() -> Result<()> {
    uses(5, DITTO, false)
}

#[test]
fn party_ditto_identity_after_transform() -> Result<()> {
    identity(5, DITTO, JOLTEON, true)
}

#[test]
fn party_ditto_moves_after_transform() -> Result<()> {
    moves(5, DITTO, true)
}

gen3_regression! {
    "Gen3 refills PP after Transform on capture. See docs/regressions.md.",
    #[test]
    fn party_ditto_uses_after_transform() -> Result<()> {
        uses(5, DITTO, true)
    }
}

#[test]
fn party_mew_identity_before_transform() -> Result<()> {
    identity(5, MEW, JOLTEON, false)
}

#[test]
fn party_mew_moves_before_transform() -> Result<()> {
    moves(5, MEW, false)
}

#[test]
fn party_mew_uses_before_transform() -> Result<()> {
    uses(5, MEW, false)
}

#[test]
fn party_mew_identity_after_transform() -> Result<()> {
    identity(5, MEW, JOLTEON, true)
}

#[test]
fn party_mew_moves_after_transform() -> Result<()> {
    moves(5, MEW, true)
}

gen3_regression! {
    "Gen3 refills PP after Transform on capture. See docs/regressions.md.",
    #[test]
    fn party_mew_uses_after_transform() -> Result<()> {
        uses(5, MEW, true)
    }
}

#[test]
fn party_slot_1_after_0_uses() -> Result<()> {
    pp(5, 0, 0)
}

#[test]
fn party_slot_1_after_1_uses() -> Result<()> {
    pp(5, 0, 1)
}

#[test]
fn party_slot_1_after_2_uses() -> Result<()> {
    pp(5, 0, 2)
}

#[test]
fn party_slot_2_after_0_uses() -> Result<()> {
    pp(5, 1, 0)
}

#[test]
fn party_slot_2_after_1_uses() -> Result<()> {
    pp(5, 1, 1)
}

#[test]
fn party_slot_2_after_2_uses() -> Result<()> {
    pp(5, 1, 2)
}

#[test]
fn party_slot_3_after_0_uses() -> Result<()> {
    pp(5, 2, 0)
}

#[test]
fn party_slot_3_after_1_uses() -> Result<()> {
    pp(5, 2, 1)
}

#[test]
fn party_slot_3_after_2_uses() -> Result<()> {
    pp(5, 2, 2)
}

#[test]
fn party_slot_4_after_0_uses() -> Result<()> {
    pp(5, 3, 0)
}

#[test]
fn party_slot_4_after_1_uses() -> Result<()> {
    pp(5, 3, 1)
}

#[test]
fn party_slot_4_after_2_uses() -> Result<()> {
    pp(5, 3, 2)
}

#[test]
fn party_sketch_after_sketch() -> Result<()> {
    copied(5, SKETCH, SKETCH)
}

#[test]
fn party_sketch_after_splash() -> Result<()> {
    copied(5, SKETCH, SPLASH)
}

#[test]
fn party_mimic_after_mimic() -> Result<()> {
    copied(5, MIMIC, MIMIC)
}

#[test]
fn party_mimic_after_splash() -> Result<()> {
    copied(5, MIMIC, SPLASH)
}

#[test]
fn box_ditto_identity_before_transform() -> Result<()> {
    identity(6, DITTO, JOLTEON, false)
}

#[test]
fn box_ditto_moves_before_transform() -> Result<()> {
    moves(6, DITTO, false)
}

#[test]
fn box_ditto_uses_before_transform() -> Result<()> {
    uses(6, DITTO, false)
}

#[test]
fn box_ditto_identity_after_transform() -> Result<()> {
    identity(6, DITTO, JOLTEON, true)
}

#[test]
fn box_ditto_moves_after_transform() -> Result<()> {
    moves(6, DITTO, true)
}

#[test]
fn box_ditto_uses_after_transform() -> Result<()> {
    uses(6, DITTO, true)
}

#[test]
fn box_mew_identity_before_transform() -> Result<()> {
    identity(6, MEW, JOLTEON, false)
}

#[test]
fn box_mew_moves_before_transform() -> Result<()> {
    moves(6, MEW, false)
}

#[test]
fn box_mew_uses_before_transform() -> Result<()> {
    uses(6, MEW, false)
}

#[test]
fn box_mew_identity_after_transform() -> Result<()> {
    identity(6, MEW, JOLTEON, true)
}

#[test]
fn box_mew_moves_after_transform() -> Result<()> {
    moves(6, MEW, true)
}

#[test]
fn box_mew_uses_after_transform() -> Result<()> {
    uses(6, MEW, true)
}

#[test]
fn box_slot_1_after_0_uses() -> Result<()> {
    pp(6, 0, 0)
}

#[test]
fn box_slot_1_after_1_uses() -> Result<()> {
    pp(6, 0, 1)
}

#[test]
fn box_slot_1_after_2_uses() -> Result<()> {
    pp(6, 0, 2)
}

#[test]
fn box_slot_2_after_0_uses() -> Result<()> {
    pp(6, 1, 0)
}

#[test]
fn box_slot_2_after_1_uses() -> Result<()> {
    pp(6, 1, 1)
}

#[test]
fn box_slot_2_after_2_uses() -> Result<()> {
    pp(6, 1, 2)
}

#[test]
fn box_slot_3_after_0_uses() -> Result<()> {
    pp(6, 2, 0)
}

#[test]
fn box_slot_3_after_1_uses() -> Result<()> {
    pp(6, 2, 1)
}

#[test]
fn box_slot_3_after_2_uses() -> Result<()> {
    pp(6, 2, 2)
}

#[test]
fn box_slot_4_after_0_uses() -> Result<()> {
    pp(6, 3, 0)
}

#[test]
fn box_slot_4_after_1_uses() -> Result<()> {
    pp(6, 3, 1)
}

#[test]
fn box_slot_4_after_2_uses() -> Result<()> {
    pp(6, 3, 2)
}

#[test]
fn box_sketch_after_sketch() -> Result<()> {
    copied(6, SKETCH, SKETCH)
}

#[test]
fn box_sketch_after_splash() -> Result<()> {
    copied(6, SKETCH, SPLASH)
}

#[test]
fn box_mimic_after_mimic() -> Result<()> {
    copied(6, MIMIC, MIMIC)
}

#[test]
fn box_mimic_after_splash() -> Result<()> {
    copied(6, MIMIC, SPLASH)
}

gen3_only! {
    #[test]
    fn party_ditto_identity_before_copying_combusken() -> Result<()> {
        identity(5, DITTO, COMBUSKEN, false)
    }

    #[test]
    fn party_ditto_identity_after_copying_combusken() -> Result<()> {
        identity(5, DITTO, COMBUSKEN, true)
    }

    #[test]
    fn party_mew_identity_before_copying_combusken() -> Result<()> {
        identity(5, MEW, COMBUSKEN, false)
    }

    #[test]
    fn party_mew_identity_after_copying_combusken() -> Result<()> {
        identity(5, MEW, COMBUSKEN, true)
    }

    #[test]
    fn box_ditto_identity_before_copying_combusken() -> Result<()> {
        identity(6, DITTO, COMBUSKEN, false)
    }

    #[test]
    fn box_ditto_identity_after_copying_combusken() -> Result<()> {
        identity(6, DITTO, COMBUSKEN, true)
    }

    #[test]
    fn box_mew_identity_before_copying_combusken() -> Result<()> {
        identity(6, MEW, COMBUSKEN, false)
    }

    #[test]
    fn box_mew_identity_after_copying_combusken() -> Result<()> {
        identity(6, MEW, COMBUSKEN, true)
    }
}

// Level 10 Ditto on Route 34 knows only Transform. Even though the
// active moves change, the wild PP record has already paid for it.
fn route_34(size: usize, copy: bool) -> Result<()> {
    let mut b = Battle::builder(
        vec![mon(EEVEE, [TACKLE, TAIL_WHIP]).level(20); size],
        mon(DITTO, [TRANSFORM]).level(10),
    )
    .wild()
    .bag([(MASTER_BALL, 1)])
    .start()?;
    let next = if copy {
        b.turn(TAIL_WHIP, TRANSFORM)?;
        assert!(b.opponent().transformed());
        assert_eq!(b.opponent().species, EEVEE);
        TAIL_WHIP
    } else {
        TRANSFORM
    };
    let pp = if copy { 9 } else { 10 };
    assert_eq!(b.emulator().byte("wWildMonPP")?, pp);
    let m = catch(&mut b, size, next)?;
    assert_eq!(m.species, DITTO);
    assert_eq!(m.moves, [TRANSFORM, NO_MOVE, NO_MOVE, NO_MOVE]);
    assert_eq!(
        m.pp(TRANSFORM),
        if size == 6 || crate::GEN == 2 { 10 } else { pp }
    );
    Ok(())
}

fn failed(size: usize, choice: Move) -> Result<()> {
    let mut b = Battle::builder(
        vec![mon(MEW, [TRANSFORM, DEFENSE_CURL]); size],
        mon(DITTO, [TRANSFORM]).level(10),
    )
    .wild()
    .bag([(MASTER_BALL, 1)])
    .start()?;
    b.turn(choice, TRANSFORM)?;
    let success = choice != TRANSFORM;
    assert_eq!(b.opponent().transformed(), success);
    assert_eq!(b.emulator().byte("wWildMonPP")?, 9);
    let m = catch(&mut b, size, TRANSFORM)?;
    let restores = size == 6 || (success && crate::GEN == 2);
    assert_eq!(m.pp(TRANSFORM), if restores { 10 } else { 9 });
    Ok(())
}

fn earlier_move(size: usize, copy: bool) -> Result<()> {
    let mut b = Battle::builder(
        vec![mon(JOLTEON, [SPLASH, DEFENSE_CURL]); size],
        mon(MEW, [POUND, TRANSFORM]).level(10),
    )
    .wild()
    .bag([(MASTER_BALL, 1)])
    .start()?;
    b.turn(SPLASH, POUND)?;
    let next = if copy {
        b.turn(SPLASH, TRANSFORM)?;
        SPLASH
    } else {
        TRANSFORM
    };
    assert_eq!(b.emulator().byte("wWildMonPP")?, 34);
    let m = catch(&mut b, size, next)?;
    assert_eq!(m.species, MEW);
    assert_eq!(
        m.pp(POUND),
        if size == 6 || (crate::GEN == 2 && copy) {
            35
        } else {
            34
        }
    );
    Ok(())
}
gen3_regression! {
    "Gen3 refills PP after Transform on capture. See docs/regressions.md.",
    #[test]
    fn party_route_34_after_transform() -> Result<()> {
        route_34(5, true)
    }
}

gen3_regression! {
    "Gen3 refills PP after Transform on capture. See docs/regressions.md.",
    #[test]
    fn party_pound_after_transform() -> Result<()> {
        earlier_move(5, true)
    }
}

#[test]
fn party_route_34_before_transform() -> Result<()> {
    route_34(5, false)
}

#[test]
fn party_pound_before_transform() -> Result<()> {
    earlier_move(5, false)
}

#[test]
fn party_transform_against_a_transformed_target() -> Result<()> {
    failed(5, TRANSFORM)
}

gen3_regression! {
    "Gen3 refills PP after Transform on capture. See docs/regressions.md.",
    #[test]
    fn party_transform_against_a_regular_target() -> Result<()> {
        failed(5, DEFENSE_CURL)
    }
}

#[test]
fn box_route_34_after_transform() -> Result<()> {
    route_34(6, true)
}

#[test]
fn box_pound_after_transform() -> Result<()> {
    earlier_move(6, true)
}

#[test]
fn box_route_34_before_transform() -> Result<()> {
    route_34(6, false)
}

#[test]
fn box_pound_before_transform() -> Result<()> {
    earlier_move(6, false)
}

#[test]
fn box_transform_against_a_transformed_target() -> Result<()> {
    failed(6, TRANSFORM)
}

#[test]
fn box_transform_against_a_regular_target() -> Result<()> {
    failed(6, DEFENSE_CURL)
}
