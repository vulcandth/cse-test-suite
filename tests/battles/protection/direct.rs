use super::*;

fn turn(side: Side, shield: Move, movement: Move) -> Result<Turn> {
    let mut b = battle(
        side,
        mon(MEW, [shield, SPLASH]).item(item::LEFTOVERS),
        mon(EEVEE, [movement]).level(35),
    )?;
    // Keep the trainer-only failure roll independent of accuracy. Crystal
    // also samples Thief's guaranteed effect, which CSE no longer needs.
    match movement {
        SING | GRASSWHISTLE => {
            b.optional_roll_for("BattleCommand_SleepTarget.CheckAIRandomFail", 255)
        }
        TOXIC | WILL_O_WISP => b.optional_roll_for("BattleCommand_Poison.do_poison", 255),
        GROWL | SCREECH | SAND_ATTACK | SMOKESCREEN | SWEET_SCENT => {
            b.optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255)
        }
        THIEF => b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0),
        _ => &mut b,
    };
    let t = play(&mut b, side, shield, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).protected(), shield != ENDURE);
    assert_eq!(t.after_first.active(side).enduring(), shield == ENDURE);
    assert_eq!(
        t.before.active(side.other()).pp(movement),
        t.after.active(side.other()).pp(movement) + 1
    );
    Ok(t)
}

fn check_items(t: &Turn, defender: Side, transferred: bool) {
    let items = if transferred {
        (item::LEFTOVERS, item::NO_ITEM)
    } else {
        (item::NO_ITEM, item::LEFTOVERS)
    };
    assert_eq!(t.after.active(defender.other()).item, items.0);
    assert_eq!(t.after.active(defender).item, items.1);
}

fn direct(side: Side, shield: Move, movement: Move) -> Result<()> {
    let t = turn(side, shield, movement)?;
    let a = t.after.active(side);
    let hit = shield == ENDURE;
    let applied = match movement {
        DRAGON_RAGE => t.hits.first().is_some_and(|h| h.damage() == 40),
        DOUBLE_KICK => t.hits.len() == 2,
        HYPER_VOICE => t.hits.len() == 1,
        THUNDER_WAVE => a.status == Status::Paralysis,
        SING | GRASSWHISTLE => matches!(a.status, Status::Sleep(_)),
        LEECH_SEED => a.seeded(),
        WRAP | FIRE_SPIN | WHIRLPOOL | BIND | CLAMP => a.wrap_turns > 0,
        GROWL => a.stage(Attack) == -1,
        SCREECH => a.stage(Defense) == -2,
        SAND_ATTACK | SMOKESCREEN => a.stage(Accuracy) == -1,
        SWEET_SCENT => a.stage(Evasion) == -1,
        CONFUSE_RAY => a.confused(),
        SWAGGER => a.confused() && a.stage(Attack) == 2,
        THIEF => {
            // Endure lets the attack hit. The attacker may still be unable to steal.
            let steals = hit && (crate::GEN == 2 || side == Opponent);
            check_items(&t, side, steals);
            t.hits.len() == 1
        }
        DISABLE => a.disable_turns > 0,
        ENCORE => a.encore_turns > 0,
        TOXIC => a.status == Status::Toxic,
        FORESIGHT | ODOR_SLEUTH => a.identified(),
        LOCK_ON | MIND_READER => a.locked_on(),
        _ => unreachable!(),
    };
    assert_eq!(applied, hit);
    if !hit {
        assert!(t.hits.is_empty());
        assert_eq!(a.item, item::LEFTOVERS);
        assert_eq!(a.status, Status::Healthy);
        for stat in [Attack, Defense, Accuracy, Evasion] {
            assert_eq!(a.stage(stat), 0);
        }
        assert!(!a.confused());
    }
    Ok(())
}
both_sides!(protect_against_dragon_rage, direct(PROTECT, DRAGON_RAGE));
both_sides!(detect_against_dragon_rage, direct(DETECT, DRAGON_RAGE));
both_sides!(endure_against_dragon_rage, direct(ENDURE, DRAGON_RAGE));
both_sides!(protect_against_double_kick, direct(PROTECT, DOUBLE_KICK));
both_sides!(detect_against_double_kick, direct(DETECT, DOUBLE_KICK));
both_sides!(endure_against_double_kick, direct(ENDURE, DOUBLE_KICK));
both_sides!(protect_against_thunder_wave, direct(PROTECT, THUNDER_WAVE));
both_sides!(detect_against_thunder_wave, direct(DETECT, THUNDER_WAVE));
both_sides!(endure_against_thunder_wave, direct(ENDURE, THUNDER_WAVE));
both_sides!(protect_against_sing, direct(PROTECT, SING));
both_sides!(detect_against_sing, direct(DETECT, SING));
both_sides!(endure_against_sing, direct(ENDURE, SING));
both_sides!(protect_against_leech_seed, direct(PROTECT, LEECH_SEED));
both_sides!(detect_against_leech_seed, direct(DETECT, LEECH_SEED));
both_sides!(endure_against_leech_seed, direct(ENDURE, LEECH_SEED));
both_sides!(protect_against_wrap, direct(PROTECT, WRAP));
both_sides!(detect_against_wrap, direct(DETECT, WRAP));
both_sides!(endure_against_wrap, direct(ENDURE, WRAP));
both_sides!(protect_against_fire_spin, direct(PROTECT, FIRE_SPIN));
both_sides!(detect_against_fire_spin, direct(DETECT, FIRE_SPIN));
both_sides!(endure_against_fire_spin, direct(ENDURE, FIRE_SPIN));
both_sides!(protect_against_whirlpool, direct(PROTECT, WHIRLPOOL));
both_sides!(detect_against_whirlpool, direct(DETECT, WHIRLPOOL));
both_sides!(endure_against_whirlpool, direct(ENDURE, WHIRLPOOL));
both_sides!(protect_against_bind, direct(PROTECT, BIND));
both_sides!(detect_against_bind, direct(DETECT, BIND));
both_sides!(endure_against_bind, direct(ENDURE, BIND));
both_sides!(protect_against_clamp, direct(PROTECT, CLAMP));
both_sides!(detect_against_clamp, direct(DETECT, CLAMP));
both_sides!(endure_against_clamp, direct(ENDURE, CLAMP));
both_sides!(protect_against_growl, direct(PROTECT, GROWL));
both_sides!(detect_against_growl, direct(DETECT, GROWL));
both_sides!(endure_against_growl, direct(ENDURE, GROWL));
both_sides!(protect_against_confuse_ray, direct(PROTECT, CONFUSE_RAY));
both_sides!(detect_against_confuse_ray, direct(DETECT, CONFUSE_RAY));
both_sides!(endure_against_confuse_ray, direct(ENDURE, CONFUSE_RAY));
both_sides!(protect_against_screech, direct(PROTECT, SCREECH));
both_sides!(detect_against_screech, direct(DETECT, SCREECH));
both_sides!(endure_against_screech, direct(ENDURE, SCREECH));
both_sides!(protect_against_swagger, direct(PROTECT, SWAGGER));
both_sides!(detect_against_swagger, direct(DETECT, SWAGGER));
both_sides!(endure_against_swagger, direct(ENDURE, SWAGGER));
both_sides!(protect_against_thief, direct(PROTECT, THIEF));
both_sides!(detect_against_thief, direct(DETECT, THIEF));
both_sides!(
    endure_against_thief,
    direct(ENDURE, THIEF),
    ignore_gen3_player =
        "Gen3 opponents can take the player's item through Endure. See docs/regressions.md."
);
both_sides!(protect_against_disable, direct(PROTECT, DISABLE));
both_sides!(detect_against_disable, direct(DETECT, DISABLE));
both_sides!(endure_against_disable, direct(ENDURE, DISABLE));
both_sides!(protect_against_encore, direct(PROTECT, ENCORE));
both_sides!(detect_against_encore, direct(DETECT, ENCORE));
both_sides!(endure_against_encore, direct(ENDURE, ENCORE));
both_sides!(protect_against_toxic, direct(PROTECT, TOXIC));
both_sides!(detect_against_toxic, direct(DETECT, TOXIC));
both_sides!(endure_against_toxic, direct(ENDURE, TOXIC));
both_sides!(protect_against_sand_attack, direct(PROTECT, SAND_ATTACK));
both_sides!(detect_against_sand_attack, direct(DETECT, SAND_ATTACK));
both_sides!(endure_against_sand_attack, direct(ENDURE, SAND_ATTACK));
both_sides!(protect_against_smokescreen, direct(PROTECT, SMOKESCREEN));
both_sides!(detect_against_smokescreen, direct(DETECT, SMOKESCREEN));
both_sides!(endure_against_smokescreen, direct(ENDURE, SMOKESCREEN));
both_sides!(protect_against_sweet_scent, direct(PROTECT, SWEET_SCENT));
both_sides!(detect_against_sweet_scent, direct(DETECT, SWEET_SCENT));
both_sides!(endure_against_sweet_scent, direct(ENDURE, SWEET_SCENT));
both_sides!(protect_against_foresight, direct(PROTECT, FORESIGHT));
both_sides!(detect_against_foresight, direct(DETECT, FORESIGHT));
both_sides!(endure_against_foresight, direct(ENDURE, FORESIGHT));
both_sides!(protect_against_lock_on, direct(PROTECT, LOCK_ON));
both_sides!(detect_against_lock_on, direct(DETECT, LOCK_ON));
both_sides!(endure_against_lock_on, direct(ENDURE, LOCK_ON));
both_sides!(protect_against_mind_reader, direct(PROTECT, MIND_READER));
both_sides!(detect_against_mind_reader, direct(DETECT, MIND_READER));
both_sides!(endure_against_mind_reader, direct(ENDURE, MIND_READER));

gen3_only! {
    fn burn(side: Side, shield: Move) -> Result<()> {
        let t = turn(side, shield, WILL_O_WISP)?;
        assert_eq!(
            t.after.active(side).status,
            if shield == ENDURE {
                Status::Burn
            } else {
                Status::Healthy
            }
        );
        Ok(())
    }
    both_sides!(protect_against_will_o_wisp, burn(PROTECT));
    both_sides!(detect_against_will_o_wisp, burn(DETECT));
    both_sides!(
        endure_against_will_o_wisp,
        burn(ENDURE),
        ignore_both = "Will-O-Wisp inflicts poison. See docs/regressions.md."
    );
    fn items(side: Side, shield: Move, attack: Move) -> Result<()> {
        let mut b = battle(
            side,
            mon(MEW, [shield]).hp(100).item(item::LEFTOVERS),
            mon(EEVEE, [attack]).level(35),
        )?;
        let t = play(&mut b, side, shield, attack)?;
        let hit = shield == ENDURE;
        let lost_recovery = if attack == TRICK {
            let swaps = hit && side == Opponent;
            check_items(&t, side, swaps);
            swaps
        } else {
            // Gen III Knock Off suppresses the held item for this battle.
            assert_eq!(t.hits.len(), usize::from(hit));
            hit
        };
        let healing = t.after.active(side).hp - t.before_residual.active(side).hp;
        assert_eq!(healing, if lost_recovery { 0 } else { 10 });
        Ok(())
    }
    both_sides!(protect_against_hyper_voice, direct(PROTECT, HYPER_VOICE));
    both_sides!(detect_against_hyper_voice, direct(DETECT, HYPER_VOICE));
    both_sides!(endure_against_hyper_voice, direct(ENDURE, HYPER_VOICE));
    both_sides!(protect_against_grasswhistle, direct(PROTECT, GRASSWHISTLE));
    both_sides!(detect_against_grasswhistle, direct(DETECT, GRASSWHISTLE));
    both_sides!(endure_against_grasswhistle, direct(ENDURE, GRASSWHISTLE));
    both_sides!(protect_against_odor_sleuth, direct(PROTECT, ODOR_SLEUTH));
    both_sides!(detect_against_odor_sleuth, direct(DETECT, ODOR_SLEUTH));
    both_sides!(endure_against_odor_sleuth, direct(ENDURE, ODOR_SLEUTH));
    both_sides!(protect_against_trick, items(PROTECT, TRICK));
    both_sides!(detect_against_trick, items(DETECT, TRICK));
    both_sides!(
        endure_against_trick,
        items(ENDURE, TRICK),
        ignore_gen3_opponent = "Trick has no swap effect. See docs/regressions.md."
    );
    both_sides!(protect_against_knock_off, items(PROTECT, KNOCK_OFF));
    both_sides!(detect_against_knock_off, items(DETECT, KNOCK_OFF));
    both_sides!(
        endure_against_knock_off,
        items(ENDURE, KNOCK_OFF),
        ignore_both = "Knock Off still permits Leftovers recovery. See docs/regressions.md."
    );
}
