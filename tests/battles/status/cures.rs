use super::*;

fn bench(side: Side, status: Status, action: Move, expected: Status) -> Result<()> {
    let team = [mon(MEW, [action]), mon(EEVEE, [SPLASH]).status(status)];
    let mut b = battle(side, team, mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.party(side, 2)?.status, status);
    let t = play(&mut b, side, action, SPLASH)?;
    assert_eq!(t.messages.has("BellChimedText"), action != SPLASH);
    assert_eq!(b.party(side, 2)?.status, expected);
    Ok(())
}

fn active(side: Side, status: Status, action: Move, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [action]).status(status),
        mon(MAGIKARP, [SPLASH]).level(5),
    )?;
    let t = play(&mut b, side, action, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.status, expected);
    if expected == Healthy {
        assert_eq!(user.hp, user.max_hp);
        assert_eq!(b.party(side, 1)?.status, Healthy);
    }
    Ok(())
}

fn other_team(side: Side, status: Status, action: Move) -> Result<()> {
    let team = [mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SPLASH]).status(status)];
    let mut b = battle(side, mon(MEW, [action]), team)?;
    play(&mut b, side, action, SPLASH)?;
    assert_eq!(b.party(side.other(), 2)?.status, status);
    Ok(())
}

both_sides!(
    heal_bell_with_sleep_on_the_bench,
    bench(Sleep(2), HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_keeps_sleep_on_the_other_team,
    other_team(Sleep(2), HEAL_BELL)
);
both_sides!(
    heal_bell_with_burn_on_the_bench,
    bench(Burn, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_keeps_burn_on_the_other_team,
    other_team(Burn, HEAL_BELL)
);
both_sides!(
    heal_bell_with_burn_on_the_user,
    active(Burn, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_with_freeze_on_the_bench,
    bench(Freeze, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_keeps_freeze_on_the_other_team,
    other_team(Freeze, HEAL_BELL)
);
both_sides!(
    heal_bell_with_poison_on_the_bench,
    bench(Poison, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_keeps_poison_on_the_other_team,
    other_team(Poison, HEAL_BELL)
);
both_sides!(
    heal_bell_with_poison_on_the_user,
    active(Poison, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_with_toxic_on_the_user,
    active(Toxic, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_with_paralysis_on_the_bench,
    bench(Paralysis, HEAL_BELL, Healthy)
);
both_sides!(
    heal_bell_keeps_paralysis_on_the_other_team,
    other_team(Paralysis, HEAL_BELL)
);
both_sides!(
    heal_bell_with_paralysis_on_the_user,
    active(Paralysis, HEAL_BELL, Healthy)
);

both_sides!(
    splash_with_sleep_on_the_bench,
    bench(Sleep(2), SPLASH, Sleep(2))
);
both_sides!(
    splash_keeps_sleep_on_the_other_team,
    other_team(Sleep(2), SPLASH)
);
both_sides!(splash_with_burn_on_the_bench, bench(Burn, SPLASH, Burn));
both_sides!(
    splash_keeps_burn_on_the_other_team,
    other_team(Burn, SPLASH)
);
both_sides!(splash_with_burn_on_the_user, active(Burn, SPLASH, Burn));
both_sides!(
    splash_with_freeze_on_the_bench,
    bench(Freeze, SPLASH, Freeze)
);
both_sides!(
    splash_keeps_freeze_on_the_other_team,
    other_team(Freeze, SPLASH)
);
both_sides!(
    splash_with_poison_on_the_bench,
    bench(Poison, SPLASH, Poison)
);
both_sides!(
    splash_keeps_poison_on_the_other_team,
    other_team(Poison, SPLASH)
);
both_sides!(
    splash_with_poison_on_the_user,
    active(Poison, SPLASH, Poison)
);
both_sides!(splash_with_toxic_on_the_user, active(Toxic, SPLASH, Toxic));
both_sides!(
    splash_with_paralysis_on_the_bench,
    bench(Paralysis, SPLASH, Paralysis)
);
both_sides!(
    splash_keeps_paralysis_on_the_other_team,
    other_team(Paralysis, SPLASH)
);
both_sides!(
    splash_with_paralysis_on_the_user,
    active(Paralysis, SPLASH, Paralysis)
);

gen3_only! {
    both_sides!(
        aromatherapy_with_sleep_on_the_bench,
        bench(Sleep(2), AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_keeps_sleep_on_the_other_team,
        other_team(Sleep(2), AROMATHERAPY)
    );
    both_sides!(
        aromatherapy_with_burn_on_the_bench,
        bench(Burn, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_keeps_burn_on_the_other_team,
        other_team(Burn, AROMATHERAPY)
    );
    both_sides!(
        aromatherapy_with_burn_on_the_user,
        active(Burn, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_with_freeze_on_the_bench,
        bench(Freeze, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_keeps_freeze_on_the_other_team,
        other_team(Freeze, AROMATHERAPY)
    );
    both_sides!(
        aromatherapy_with_poison_on_the_bench,
        bench(Poison, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_keeps_poison_on_the_other_team,
        other_team(Poison, AROMATHERAPY)
    );
    both_sides!(
        aromatherapy_with_poison_on_the_user,
        active(Poison, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_with_toxic_on_the_user,
        active(Toxic, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_with_paralysis_on_the_bench,
        bench(Paralysis, AROMATHERAPY, Healthy)
    );
    both_sides!(
        aromatherapy_keeps_paralysis_on_the_other_team,
        other_team(Paralysis, AROMATHERAPY)
    );
    both_sides!(
        aromatherapy_with_paralysis_on_the_user,
        active(Paralysis, AROMATHERAPY, Healthy)
    );
}
