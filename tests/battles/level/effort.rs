use super::*;

fn effort(start: [u8; 6], foe: Species, expected: [u8; 6]) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [DRAGON_RAGE]).evs(start),
        mon(foe, [SPLASH]).level(5).hp(1),
    )?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?, expected);
    Ok(())
}

fn earned(member: Mon, attack: Move, expected: u8) -> Result<()> {
    let mut b = trainer(member)?;
    b.turn(attack, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?, [0, 0, 0, expected, 0, 0]);
    Ok(())
}

fn participation(first: bool) -> Result<()> {
    let mut b = trainer([mon(EEVEE, [SPLASH]), mon(MEW, [QUICK_ATTACK])])?;
    b.turn(switch(2), SPLASH)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(
        b.evs(Player, if first { 1 } else { 2 })?,
        [0, 0, 0, 1, 0, 0]
    );
    Ok(())
}

fn share(active: bool, holder: bool) -> Result<()> {
    let held = if holder {
        item::EXP_SHARE
    } else {
        item::NO_ITEM
    };
    let mut b = trainer([
        mon(MEW, [QUICK_ATTACK]).item(if active { held } else { item::NO_ITEM }),
        mon(EEVEE, [SPLASH]).item(if active { item::NO_ITEM } else { held }),
    ])?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    if active {
        // Magikarp gives 80 Speed stat experience in Crystal. Both halves
        // total 80 there. CSE replaced that with one indivisible Speed EV.
        let award = b.training(Player, 1)?;
        assert_eq!(award[3], if award.len() == 5 { 80 } else { 1 });
    } else {
        assert_eq!(b.evs(Player, 2)?, [0, 0, 0, u8::from(holder), 0, 0]);
    }
    Ok(())
}
#[test]
fn a_former_active_member_gets_the_full_yield() -> Result<()> {
    participation(true)
}

#[test]
fn the_finisher_gets_the_full_yield() -> Result<()> {
    participation(false)
}

#[test]
#[ignore = "The active Exp. Share holder earns two EV yields. See docs/regressions.md."]
fn active_with_exp_share() -> Result<()> {
    share(true, true)
}

#[test]
fn active_without_exp_share() -> Result<()> {
    share(true, false)
}

#[test]
fn reserve_with_exp_share() -> Result<()> {
    share(false, true)
}

#[test]
fn reserve_without_exp_share() -> Result<()> {
    share(false, false)
}

#[test]
fn no_effort_at_level_100_without_a_knockout() -> Result<()> {
    earned(mon(MEW, [SPLASH]).level(100), SPLASH, 0)
}

gen3_regression! {
    "Level 100 still earns EVs. See docs/regressions.md.",
    #[test]
    fn level_100_effort_depends_on_generation() -> Result<()> {
        earned(
            mon(MEW, [QUICK_ATTACK]).level(100),
            QUICK_ATTACK,
            if crate::GEN == 2 { 1 } else { 0 },
        )
    }
}

#[test]
fn level_99_receives_effort() -> Result<()> {
    earned(mon(MEW, [QUICK_ATTACK]).level(99), QUICK_ATTACK, 1)
}

#[test]
fn hp_can_reach_252() -> Result<()> {
    effort([251, 0, 0, 0, 0, 0], CATERPIE, [252, 0, 0, 0, 0, 0])
}

#[test]
fn hp_cannot_exceed_252() -> Result<()> {
    effort([252, 0, 0, 0, 0, 0], CATERPIE, [252, 0, 0, 0, 0, 0])
}

#[test]
fn hp_trims_a_three_point_award() -> Result<()> {
    effort([250, 0, 0, 0, 0, 0], MEW, [252, 0, 0, 0, 0, 0])
}

#[test]
fn hp_fits_all_three_points() -> Result<()> {
    effort([249, 0, 0, 0, 0, 0], MEW, [252, 0, 0, 0, 0, 0])
}

#[test]
fn attack_can_reach_252() -> Result<()> {
    effort([0, 251, 0, 0, 0, 0], BELLSPROUT, [0, 252, 0, 0, 0, 0])
}

#[test]
fn attack_cannot_exceed_252() -> Result<()> {
    effort([0, 252, 0, 0, 0, 0], BELLSPROUT, [0, 252, 0, 0, 0, 0])
}

#[test]
fn attack_trims_a_three_point_award() -> Result<()> {
    effort([0, 250, 0, 0, 0, 0], DRAGONITE, [0, 252, 0, 0, 0, 0])
}

#[test]
fn attack_fits_all_three_points() -> Result<()> {
    effort([0, 249, 0, 0, 0, 0], DRAGONITE, [0, 252, 0, 0, 0, 0])
}

#[test]
fn defense_can_reach_252() -> Result<()> {
    effort([0, 0, 251, 0, 0, 0], CUBONE, [0, 0, 252, 0, 0, 0])
}

#[test]
fn defense_cannot_exceed_252() -> Result<()> {
    effort([0, 0, 252, 0, 0, 0], CUBONE, [0, 0, 252, 0, 0, 0])
}

#[test]
fn defense_trims_a_three_point_award() -> Result<()> {
    effort([0, 0, 250, 0, 0, 0], GOLEM, [0, 0, 252, 0, 0, 0])
}

#[test]
fn defense_fits_all_three_points() -> Result<()> {
    effort([0, 0, 249, 0, 0, 0], GOLEM, [0, 0, 252, 0, 0, 0])
}

#[test]
fn speed_can_reach_252() -> Result<()> {
    effort([0, 0, 0, 251, 0, 0], MAGIKARP, [0, 0, 0, 252, 0, 0])
}

#[test]
fn speed_cannot_exceed_252() -> Result<()> {
    effort([0, 0, 0, 252, 0, 0], MAGIKARP, [0, 0, 0, 252, 0, 0])
}

#[test]
fn speed_trims_a_three_point_award() -> Result<()> {
    effort([0, 0, 0, 250, 0, 0], CROBAT, [0, 0, 0, 252, 0, 0])
}

#[test]
fn speed_fits_all_three_points() -> Result<()> {
    effort([0, 0, 0, 249, 0, 0], CROBAT, [0, 0, 0, 252, 0, 0])
}

#[test]
fn special_attack_can_reach_252() -> Result<()> {
    effort([0, 0, 0, 0, 251, 0], ABRA, [0, 0, 0, 0, 252, 0])
}

#[test]
fn special_attack_cannot_exceed_252() -> Result<()> {
    effort([0, 0, 0, 0, 252, 0], ABRA, [0, 0, 0, 0, 252, 0])
}

#[test]
fn special_attack_trims_a_three_point_award() -> Result<()> {
    effort([0, 0, 0, 0, 250, 0], ALAKAZAM, [0, 0, 0, 0, 252, 0])
}

#[test]
fn special_attack_fits_all_three_points() -> Result<()> {
    effort([0, 0, 0, 0, 249, 0], ALAKAZAM, [0, 0, 0, 0, 252, 0])
}

#[test]
fn special_defense_can_reach_252() -> Result<()> {
    effort([0, 0, 0, 0, 0, 251], CHIKORITA, [0, 0, 0, 0, 0, 252])
}

#[test]
fn special_defense_cannot_exceed_252() -> Result<()> {
    effort([0, 0, 0, 0, 0, 252], CHIKORITA, [0, 0, 0, 0, 0, 252])
}

#[test]
fn special_defense_trims_a_three_point_award() -> Result<()> {
    effort([0, 0, 0, 0, 0, 250], BLASTOISE, [0, 0, 0, 0, 0, 252])
}

#[test]
fn special_defense_fits_all_three_points() -> Result<()> {
    effort([0, 0, 0, 0, 0, 249], BLASTOISE, [0, 0, 0, 0, 0, 252])
}

#[test]
fn hp_with_3_points_left_before_510() -> Result<()> {
    effort([0, 252, 252, 3, 0, 0], MEW, [3, 252, 252, 3, 0, 0])
}

#[test]
fn hp_with_2_points_left_before_510() -> Result<()> {
    effort([0, 252, 252, 4, 0, 0], MEW, [2, 252, 252, 4, 0, 0])
}

#[test]
fn hp_with_1_points_left_before_510() -> Result<()> {
    effort([0, 252, 252, 5, 0, 0], MEW, [1, 252, 252, 5, 0, 0])
}

#[test]
fn hp_with_0_points_left_before_510() -> Result<()> {
    effort([0, 252, 252, 6, 0, 0], MEW, [0, 252, 252, 6, 0, 0])
}

#[test]
fn attack_with_3_points_left_before_510() -> Result<()> {
    effort([0, 0, 252, 252, 3, 0], DRAGONITE, [0, 3, 252, 252, 3, 0])
}

#[test]
fn attack_with_2_points_left_before_510() -> Result<()> {
    effort([0, 0, 252, 252, 4, 0], DRAGONITE, [0, 2, 252, 252, 4, 0])
}

#[test]
fn attack_with_1_points_left_before_510() -> Result<()> {
    effort([0, 0, 252, 252, 5, 0], DRAGONITE, [0, 1, 252, 252, 5, 0])
}

#[test]
fn attack_with_0_points_left_before_510() -> Result<()> {
    effort([0, 0, 252, 252, 6, 0], DRAGONITE, [0, 0, 252, 252, 6, 0])
}

#[test]
fn defense_with_3_points_left_before_510() -> Result<()> {
    effort([0, 0, 0, 252, 252, 3], GOLEM, [0, 0, 3, 252, 252, 3])
}

#[test]
fn defense_with_2_points_left_before_510() -> Result<()> {
    effort([0, 0, 0, 252, 252, 4], GOLEM, [0, 0, 2, 252, 252, 4])
}

#[test]
fn defense_with_1_points_left_before_510() -> Result<()> {
    effort([0, 0, 0, 252, 252, 5], GOLEM, [0, 0, 1, 252, 252, 5])
}

#[test]
fn defense_with_0_points_left_before_510() -> Result<()> {
    effort([0, 0, 0, 252, 252, 6], GOLEM, [0, 0, 0, 252, 252, 6])
}

#[test]
fn speed_with_3_points_left_before_510() -> Result<()> {
    effort([3, 0, 0, 0, 252, 252], CROBAT, [3, 0, 0, 3, 252, 252])
}

#[test]
fn speed_with_2_points_left_before_510() -> Result<()> {
    effort([4, 0, 0, 0, 252, 252], CROBAT, [4, 0, 0, 2, 252, 252])
}

#[test]
fn speed_with_1_points_left_before_510() -> Result<()> {
    effort([5, 0, 0, 0, 252, 252], CROBAT, [5, 0, 0, 1, 252, 252])
}

#[test]
fn speed_with_0_points_left_before_510() -> Result<()> {
    effort([6, 0, 0, 0, 252, 252], CROBAT, [6, 0, 0, 0, 252, 252])
}

#[test]
fn special_attack_with_3_points_left_before_510() -> Result<()> {
    effort([252, 3, 0, 0, 0, 252], ALAKAZAM, [252, 3, 0, 0, 3, 252])
}

#[test]
fn special_attack_with_2_points_left_before_510() -> Result<()> {
    effort([252, 4, 0, 0, 0, 252], ALAKAZAM, [252, 4, 0, 0, 2, 252])
}

#[test]
fn special_attack_with_1_points_left_before_510() -> Result<()> {
    effort([252, 5, 0, 0, 0, 252], ALAKAZAM, [252, 5, 0, 0, 1, 252])
}

#[test]
fn special_attack_with_0_points_left_before_510() -> Result<()> {
    effort([252, 6, 0, 0, 0, 252], ALAKAZAM, [252, 6, 0, 0, 0, 252])
}

#[test]
fn special_defense_with_3_points_left_before_510() -> Result<()> {
    effort([252, 252, 3, 0, 0, 0], BLASTOISE, [252, 252, 3, 0, 0, 3])
}

#[test]
fn special_defense_with_2_points_left_before_510() -> Result<()> {
    effort([252, 252, 4, 0, 0, 0], BLASTOISE, [252, 252, 4, 0, 0, 2])
}

#[test]
fn special_defense_with_1_points_left_before_510() -> Result<()> {
    effort([252, 252, 5, 0, 0, 0], BLASTOISE, [252, 252, 5, 0, 0, 1])
}

#[test]
fn special_defense_with_0_points_left_before_510() -> Result<()> {
    effort([252, 252, 6, 0, 0, 0], BLASTOISE, [252, 252, 6, 0, 0, 0])
}
