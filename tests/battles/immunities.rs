//! Check the whole turn as well as the type chart. CSE has no Fairy type,
//! Grass still takes powder moves and Electric can still be paralyzed.
use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn attack(side: Side, movement: Move, target: Species, immune: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]).level(30), mon(target, [SPLASH]))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let target = side.other();
    let loss = t.before.active(target).hp - t.after.active(target).hp;
    assert_eq!(loss == 0, immune);
    assert_eq!(t.hits_by(side).count(), usize::from(!immune));
    assert_eq!(
        t.after.active(side).pp(movement) + 1,
        t.before.active(side).pp(movement)
    );
    if movement == SEISMIC_TOSS && !immune {
        assert_eq!(loss, 30);
    }
    Ok(())
}
both_sides!(
    normal_ignores_ghost_damage,
    attack(SHADOW_BALL, EEVEE, true)
);
both_sides!(
    shadow_ball_hits_a_non_normal_target,
    attack(SHADOW_BALL, SQUIRTLE, false)
);
both_sides!(
    ghost_ignores_fighting_fixed_damage,
    attack(SEISMIC_TOSS, GASTLY, true)
);
both_sides!(
    seismic_toss_hits_a_non_ghost_target,
    attack(SEISMIC_TOSS, EEVEE, false)
);
both_sides!(
    flying_ignores_ground_damage,
    attack(EARTHQUAKE, PIDGEY, true)
);
both_sides!(
    earthquake_hits_a_grounded_target,
    attack(EARTHQUAKE, EEVEE, false)
);
both_sides!(
    ground_ignores_electric_damage,
    attack(THUNDERBOLT, ONIX, true)
);
both_sides!(
    thunderbolt_hits_a_non_ground_target,
    attack(THUNDERBOLT, EEVEE, false)
);
both_sides!(
    dark_ignores_psychic_damage,
    attack(PSYCHIC_M, UMBREON, true)
);
both_sides!(
    psychic_hits_a_non_dark_target,
    attack(PSYCHIC_M, EEVEE, false)
);
both_sides!(
    steel_ignores_poison_damage,
    attack(SLUDGE_BOMB, MAGNEMITE, true)
);
both_sides!(
    sludge_bomb_hits_a_non_steel_target,
    attack(SLUDGE_BOMB, EEVEE, false)
);
both_sides!(
    clefairy_takes_dragon_damage,
    attack(DRAGONBREATH, CLEFAIRY, false)
);
both_sides!(dragonbreath_hits_eevee, attack(DRAGONBREATH, EEVEE, false));

fn effect(side: Side, movement: Move, target: Species, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MACHOP, [movement]).level(10),
        mon(target, [SPLASH]).level(70),
    )?;
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0)
        .optional_roll_for("BattleCommand_SleepTarget.random_loop", 1);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side.other());
    let victim = t.after.active(side.other());
    assert_eq!(victim.status, expected);
    if movement == EMBER {
        assert!(t.hits[0].damage() > 0);
    }
    Ok(())
}
use Status::{Burn, Healthy, Paralysis, Sleep, Toxic};
both_sides!(steel_blocks_toxic, effect(TOXIC, MAGNEMITE, Healthy));
both_sides!(poison_blocks_toxic, effect(TOXIC, KOFFING, Healthy));
both_sides!(a_normal_type_takes_toxic, effect(TOXIC, EEVEE, Toxic));
both_sides!(spore_affects_grass, effect(SPORE, ODDISH, Sleep(2)));
both_sides!(
    spore_affects_a_non_grass_target,
    effect(SPORE, EEVEE, Sleep(2))
);
both_sides!(fire_cannot_be_burned, effect(EMBER, CHARMANDER, Healthy));
both_sides!(ember_burns_a_non_fire_type, effect(EMBER, SQUIRTLE, Burn));
both_sides!(
    thunder_wave_paralyzes_electric,
    effect(THUNDER_WAVE, PIKACHU, Paralysis)
);
both_sides!(
    thunder_wave_paralyzes_a_non_electric_type,
    effect(THUNDER_WAVE, EEVEE, Paralysis)
);
both_sides!(
    ground_blocks_thunder_wave,
    effect(THUNDER_WAVE, ONIX, Healthy)
);

gen3_only! {
    both_sides!(
        will_o_wisp_against_fire,
        effect(WILL_O_WISP, CHARMANDER, Healthy),
        ignore_both = "Will-O-Wisp checks poison immunity. See docs/regressions.md."
    );
    both_sides!(
        will_o_wisp_against_secondary_fire,
        effect(WILL_O_WISP, HOUNDOOM, Healthy),
        ignore_both = "Will-O-Wisp checks poison immunity. See docs/regressions.md."
    );
    both_sides!(
        will_o_wisp_against_poison,
        effect(WILL_O_WISP, KOFFING, Burn),
        ignore_both = "Will-O-Wisp checks poison immunity. See docs/regressions.md."
    );
    both_sides!(
        will_o_wisp_against_secondary_poison,
        effect(WILL_O_WISP, BULBASAUR, Burn),
        ignore_both = "Will-O-Wisp checks poison immunity. See docs/regressions.md."
    );
}
