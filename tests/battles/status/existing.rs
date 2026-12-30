use super::*;

// The target acts first, even while paralyzed. One sleep tick can elapse.
// Use a low-level attacker so secondary effects are tested without a KO.
fn effect(side: Side, start: Status, attack: Move, expected: Status) -> Result<()> {
    let user = mon(EEVEE, [SPLASH]).level(80).status(start);
    let mut b = battle(side, user, mon(MACHOP, [attack]).level(10))?;
    frozen(&mut b, side, 255)
        .optional_roll_for(EFFECT, 0)
        .optional_roll_for(DURATION, 1);
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.first, side);
    if matches!(attack, ICE_BEAM | THUNDERBOLT | POISON_STING | EMBER) {
        assert!(t.hits[0].damage() > 0);
    }
    let target = t.after.active(side);
    assert_eq!(target.status, expected);
    if attack == CONFUSE_RAY {
        assert!(target.confused());
    }
    Ok(())
}

both_sides!(sing_on_a_healthy_target, effect(Healthy, SING, Sleep(2)));
both_sides!(sing_on_an_asleep_target, effect(Sleep(2), SING, Sleep(1)));
both_sides!(sing_on_a_burned_target, effect(Burn, SING, Burn));
both_sides!(sing_on_a_frozen_target, effect(Freeze, SING, Freeze));
both_sides!(sing_on_a_poisoned_target, effect(Poison, SING, Poison));
both_sides!(sing_on_a_badly_poisoned_target, effect(Toxic, SING, Toxic));
both_sides!(
    sing_on_a_paralyzed_target,
    effect(Paralysis, SING, Paralysis)
);

both_sides!(glare_on_a_healthy_target, effect(Healthy, GLARE, Paralysis));
both_sides!(glare_on_an_asleep_target, effect(Sleep(2), GLARE, Sleep(1)));
both_sides!(glare_on_a_burned_target, effect(Burn, GLARE, Burn));
both_sides!(glare_on_a_frozen_target, effect(Freeze, GLARE, Freeze));
both_sides!(glare_on_a_poisoned_target, effect(Poison, GLARE, Poison));
both_sides!(
    glare_on_a_badly_poisoned_target,
    effect(Toxic, GLARE, Toxic)
);
both_sides!(
    glare_on_a_paralyzed_target,
    effect(Paralysis, GLARE, Paralysis)
);

both_sides!(
    poisonpowder_on_a_healthy_target,
    effect(Healthy, POISONPOWDER, Poison)
);
both_sides!(
    poisonpowder_on_an_asleep_target,
    effect(Sleep(2), POISONPOWDER, Sleep(1))
);
both_sides!(
    poisonpowder_on_a_burned_target,
    effect(Burn, POISONPOWDER, Burn)
);
both_sides!(
    poisonpowder_on_a_frozen_target,
    effect(Freeze, POISONPOWDER, Freeze)
);
both_sides!(
    poisonpowder_on_a_poisoned_target,
    effect(Poison, POISONPOWDER, Poison)
);
both_sides!(
    poisonpowder_on_a_badly_poisoned_target,
    effect(Toxic, POISONPOWDER, Toxic)
);
both_sides!(
    poisonpowder_on_a_paralyzed_target,
    effect(Paralysis, POISONPOWDER, Paralysis)
);

both_sides!(toxic_on_a_healthy_target, effect(Healthy, TOXIC, Toxic));
both_sides!(toxic_on_an_asleep_target, effect(Sleep(2), TOXIC, Sleep(1)));
both_sides!(toxic_on_a_burned_target, effect(Burn, TOXIC, Burn));
both_sides!(toxic_on_a_frozen_target, effect(Freeze, TOXIC, Freeze));
both_sides!(toxic_on_a_poisoned_target, effect(Poison, TOXIC, Poison));
both_sides!(
    toxic_on_a_badly_poisoned_target,
    effect(Toxic, TOXIC, Toxic)
);
both_sides!(
    toxic_on_a_paralyzed_target,
    effect(Paralysis, TOXIC, Paralysis)
);

both_sides!(
    ice_beam_on_a_healthy_target,
    effect(Healthy, ICE_BEAM, Freeze)
);
both_sides!(
    ice_beam_on_an_asleep_target,
    effect(Sleep(2), ICE_BEAM, Sleep(1))
);
both_sides!(ice_beam_on_a_burned_target, effect(Burn, ICE_BEAM, Burn));
both_sides!(
    ice_beam_on_a_frozen_target,
    effect(Freeze, ICE_BEAM, Freeze)
);
both_sides!(
    ice_beam_on_a_poisoned_target,
    effect(Poison, ICE_BEAM, Poison)
);
both_sides!(
    ice_beam_on_a_badly_poisoned_target,
    effect(Toxic, ICE_BEAM, Toxic)
);
both_sides!(
    ice_beam_on_a_paralyzed_target,
    effect(Paralysis, ICE_BEAM, Paralysis)
);

both_sides!(
    thunderbolt_on_a_healthy_target,
    effect(Healthy, THUNDERBOLT, Paralysis)
);
both_sides!(
    thunderbolt_on_an_asleep_target,
    effect(Sleep(2), THUNDERBOLT, Sleep(1))
);
both_sides!(
    thunderbolt_on_a_burned_target,
    effect(Burn, THUNDERBOLT, Burn)
);
both_sides!(
    thunderbolt_on_a_frozen_target,
    effect(Freeze, THUNDERBOLT, Freeze)
);
both_sides!(
    thunderbolt_on_a_poisoned_target,
    effect(Poison, THUNDERBOLT, Poison)
);
both_sides!(
    thunderbolt_on_a_badly_poisoned_target,
    effect(Toxic, THUNDERBOLT, Toxic)
);
both_sides!(
    thunderbolt_on_a_paralyzed_target,
    effect(Paralysis, THUNDERBOLT, Paralysis)
);

both_sides!(
    poison_sting_on_a_healthy_target,
    effect(Healthy, POISON_STING, Poison)
);
both_sides!(
    poison_sting_on_an_asleep_target,
    effect(Sleep(2), POISON_STING, Sleep(1))
);
both_sides!(
    poison_sting_on_a_burned_target,
    effect(Burn, POISON_STING, Burn)
);
both_sides!(
    poison_sting_on_a_frozen_target,
    effect(Freeze, POISON_STING, Freeze)
);
both_sides!(
    poison_sting_on_a_poisoned_target,
    effect(Poison, POISON_STING, Poison)
);
both_sides!(
    poison_sting_on_a_badly_poisoned_target,
    effect(Toxic, POISON_STING, Toxic)
);
both_sides!(
    poison_sting_on_a_paralyzed_target,
    effect(Paralysis, POISON_STING, Paralysis)
);

both_sides!(ember_on_a_healthy_target, effect(Healthy, EMBER, Burn));
both_sides!(ember_on_an_asleep_target, effect(Sleep(2), EMBER, Sleep(1)));
both_sides!(ember_on_a_burned_target, effect(Burn, EMBER, Burn));
both_sides!(ember_on_a_frozen_target, effect(Freeze, EMBER, Healthy));
both_sides!(ember_on_a_poisoned_target, effect(Poison, EMBER, Poison));
both_sides!(
    ember_on_a_badly_poisoned_target,
    effect(Toxic, EMBER, Toxic)
);
both_sides!(
    ember_on_a_paralyzed_target,
    effect(Paralysis, EMBER, Paralysis)
);

both_sides!(
    confuse_ray_on_a_healthy_target,
    effect(Healthy, CONFUSE_RAY, Healthy)
);
both_sides!(
    confuse_ray_on_an_asleep_target,
    effect(Sleep(2), CONFUSE_RAY, Sleep(1))
);
both_sides!(
    confuse_ray_on_a_burned_target,
    effect(Burn, CONFUSE_RAY, Burn)
);
both_sides!(
    confuse_ray_on_a_frozen_target,
    effect(Freeze, CONFUSE_RAY, Freeze)
);
both_sides!(
    confuse_ray_on_a_poisoned_target,
    effect(Poison, CONFUSE_RAY, Poison)
);
both_sides!(
    confuse_ray_on_a_badly_poisoned_target,
    effect(Toxic, CONFUSE_RAY, Toxic)
);
both_sides!(
    confuse_ray_on_a_paralyzed_target,
    effect(Paralysis, CONFUSE_RAY, Paralysis)
);

gen3_only! {
    both_sides!(
        will_o_wisp_on_a_healthy_target,
        effect(Healthy, WILL_O_WISP, Burn),
        ignore_both = "Will-O-Wisp uses the poison effect. See docs/regressions.md."
    );
    both_sides!(
        will_o_wisp_on_an_asleep_target,
        effect(Sleep(2), WILL_O_WISP, Sleep(1))
    );
    both_sides!(
        will_o_wisp_on_a_burned_target,
        effect(Burn, WILL_O_WISP, Burn)
    );
    both_sides!(
        will_o_wisp_on_a_frozen_target,
        effect(Freeze, WILL_O_WISP, Freeze)
    );
    both_sides!(
        will_o_wisp_on_a_poisoned_target,
        effect(Poison, WILL_O_WISP, Poison)
    );
    both_sides!(
        will_o_wisp_on_a_badly_poisoned_target,
        effect(Toxic, WILL_O_WISP, Toxic)
    );
    both_sides!(
        will_o_wisp_on_a_paralyzed_target,
        effect(Paralysis, WILL_O_WISP, Paralysis)
    );
}
