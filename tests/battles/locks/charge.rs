use super::*;
fn prepare(side: Side, movement: Move, status: Status, pp: u8) -> Result<Battle> {
    let user = mon(EEVEE, [SPLASH, movement])
        .status(status)
        .pp(movement, pp);
    battle(side, [user, reserve()], mon(MEW, [SPLASH, PROTECT]))
}

fn charge(side: Side, movement: Move, pp: u8, first: Move, last: Move) -> Result<()> {
    let mut b = prepare(side, movement, Status::Healthy, pp)?;
    let t = play(&mut b, side, movement, first)?;
    assert_eq!(t.hits.len(), 0);
    let user = t.after.active(side);
    assert!(user.charging());
    assert_eq!(user.airborne(), matches!(movement, FLY | BOUNCE));
    assert_eq!(user.underground(), movement == DIG);
    assert_eq!(user.diving(), movement == DIVE);
    assert_eq!(user.stage(Defense), i8::from(movement == SKULL_BASH));
    check_lock(&b, side)?;
    assert_eq!(user.pp(movement), pp - 1);
    let t = play(&mut b, side, Continue, last)?;
    assert_eq!(t.hits_by(side).count(), usize::from(last != PROTECT));
    if last != PROTECT {
        assert_eq!(t.hits[0].movement, movement);
    }
    let user = t.after.active(side);
    assert!(!user.airborne() && !user.underground() && !user.diving());
    assert_eq!(user.pp(movement), pp - 1);
    assert_eq!(b.party(side, 1)?.pp(movement), pp - 1);
    free(&b, side)
}

fn interrupt(side: Side, movement: Move, roll: u8, hits: usize) -> Result<()> {
    let mut b = prepare(side, movement, Status::Paralysis, 3)?;
    let t = play(b.rolls([64]), side, movement, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.diving(), movement == DIVE);
    assert_eq!(user.airborne(), matches!(movement, FLY | BOUNCE));
    check_lock(&b, side)?;
    let t = play(b.rolls([roll]), side, Continue, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(t.hits_by(side).count(), hits);
    assert_eq!(user.pp(movement), 2);
    assert!(!user.airborne() && !user.underground() && !user.diving());
    free(&b, side)
}

both_sides!(fly_pays_one_pp_on_charge, charge(FLY, 3, SPLASH, SPLASH));
both_sides!(fly_attacks_on_the_last_pp, charge(FLY, 1, SPLASH, SPLASH));
both_sides!(
    fly_ignores_protect_during_charge,
    charge(FLY, 3, PROTECT, SPLASH)
);
both_sides!(
    fly_stops_at_protect_during_release,
    charge(FLY, 3, SPLASH, PROTECT)
);
both_sides!(fly_interrupted_by_paralysis, interrupt(FLY, 0, 0));
both_sides!(fly_permitted_by_paralysis, interrupt(FLY, 64, 1));

both_sides!(dig_pays_one_pp_on_charge, charge(DIG, 3, SPLASH, SPLASH));
both_sides!(dig_attacks_on_the_last_pp, charge(DIG, 1, SPLASH, SPLASH));
both_sides!(
    dig_ignores_protect_during_charge,
    charge(DIG, 3, PROTECT, SPLASH)
);
both_sides!(
    dig_stops_at_protect_during_release,
    charge(DIG, 3, SPLASH, PROTECT)
);
both_sides!(dig_interrupted_by_paralysis, interrupt(DIG, 0, 0));
both_sides!(dig_permitted_by_paralysis, interrupt(DIG, 64, 1));

both_sides!(
    solarbeam_pays_one_pp_on_charge,
    charge(SOLARBEAM, 3, SPLASH, SPLASH)
);
both_sides!(
    solarbeam_attacks_on_the_last_pp,
    charge(SOLARBEAM, 1, SPLASH, SPLASH)
);
both_sides!(
    solarbeam_ignores_protect_during_charge,
    charge(SOLARBEAM, 3, PROTECT, SPLASH)
);
both_sides!(
    solarbeam_stops_at_protect_during_release,
    charge(SOLARBEAM, 3, SPLASH, PROTECT)
);
both_sides!(
    solarbeam_interrupted_by_paralysis,
    interrupt(SOLARBEAM, 0, 0)
);
both_sides!(
    solarbeam_permitted_by_paralysis,
    interrupt(SOLARBEAM, 64, 1)
);

both_sides!(
    razor_wind_pays_one_pp_on_charge,
    charge(RAZOR_WIND, 3, SPLASH, SPLASH)
);
both_sides!(
    razor_wind_attacks_on_the_last_pp,
    charge(RAZOR_WIND, 1, SPLASH, SPLASH)
);
both_sides!(
    razor_wind_ignores_protect_during_charge,
    charge(RAZOR_WIND, 3, PROTECT, SPLASH)
);
both_sides!(
    razor_wind_stops_at_protect_during_release,
    charge(RAZOR_WIND, 3, SPLASH, PROTECT)
);
both_sides!(
    razor_wind_interrupted_by_paralysis,
    interrupt(RAZOR_WIND, 0, 0)
);
both_sides!(
    razor_wind_permitted_by_paralysis,
    interrupt(RAZOR_WIND, 64, 1)
);

both_sides!(
    sky_attack_pays_one_pp_on_charge,
    charge(SKY_ATTACK, 3, SPLASH, SPLASH)
);
both_sides!(
    sky_attack_attacks_on_the_last_pp,
    charge(SKY_ATTACK, 1, SPLASH, SPLASH)
);
both_sides!(
    sky_attack_ignores_protect_during_charge,
    charge(SKY_ATTACK, 3, PROTECT, SPLASH)
);
both_sides!(
    sky_attack_stops_at_protect_during_release,
    charge(SKY_ATTACK, 3, SPLASH, PROTECT)
);
both_sides!(
    sky_attack_interrupted_by_paralysis,
    interrupt(SKY_ATTACK, 0, 0)
);
both_sides!(
    sky_attack_permitted_by_paralysis,
    interrupt(SKY_ATTACK, 64, 1)
);

both_sides!(
    skull_bash_pays_one_pp_on_charge,
    charge(SKULL_BASH, 3, SPLASH, SPLASH)
);
both_sides!(
    skull_bash_attacks_on_the_last_pp,
    charge(SKULL_BASH, 1, SPLASH, SPLASH)
);
both_sides!(
    skull_bash_ignores_protect_during_charge,
    charge(SKULL_BASH, 3, PROTECT, SPLASH)
);
both_sides!(
    skull_bash_stops_at_protect_during_release,
    charge(SKULL_BASH, 3, SPLASH, PROTECT)
);
both_sides!(
    skull_bash_interrupted_by_paralysis,
    interrupt(SKULL_BASH, 0, 0)
);
both_sides!(
    skull_bash_permitted_by_paralysis,
    interrupt(SKULL_BASH, 64, 1)
);

gen3_only! {
    both_sides!(dive_pays_one_pp_on_charge, charge(DIVE, 3, SPLASH, SPLASH));
    both_sides!(dive_attacks_on_the_last_pp, charge(DIVE, 1, SPLASH, SPLASH));
    both_sides!(
        dive_ignores_protect_during_charge,
        charge(DIVE, 3, PROTECT, SPLASH)
    );
    both_sides!(
        dive_stops_at_protect_during_release,
        charge(DIVE, 3, SPLASH, PROTECT)
    );
    both_sides!(dive_interrupted_by_paralysis, interrupt(DIVE, 0, 0));
    both_sides!(dive_permitted_by_paralysis, interrupt(DIVE, 64, 1));
    both_sides!(
        bounce_pays_one_pp_on_charge,
        charge(BOUNCE, 3, SPLASH, SPLASH)
    );
    both_sides!(bounce_attacks_on_the_last_pp, charge(BOUNCE, 1, SPLASH, SPLASH));
    both_sides!(bounce_ignores_protect_during_charge, charge(BOUNCE, 3, PROTECT, SPLASH));
    both_sides!(bounce_stops_at_protect_during_release, charge(BOUNCE, 3, SPLASH, PROTECT));
    both_sides!(bounce_interrupted_by_paralysis, interrupt(BOUNCE, 0, 0));
    both_sides!(bounce_permitted_by_paralysis, interrupt(BOUNCE, 64, 1));
}

fn sun(side: Side, setup: Move, attack: Move, instant: bool) -> Result<()> {
    let user = mon(MEW, [attack, SPLASH]).pp(attack, 2);
    let mut b = battle(
        side,
        [user, reserve()],
        mon(SNORLAX, [SUNNY_DAY, RAIN_DANCE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, attack, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(instant));
    assert_eq!(t.after.active(side).pp(attack), 1);
    if instant {
        free(&b, side)
    } else {
        check_lock(&b, side)
    }
}
both_sides!(sun_skips_solarbeam_charge, sun(SUNNY_DAY, SOLARBEAM, true));
both_sides!(
    rain_keeps_solarbeam_charge,
    sun(RAIN_DANCE, SOLARBEAM, false)
);
both_sides!(
    clear_weather_keeps_solarbeam_charge,
    sun(SPLASH, SOLARBEAM, false)
);
both_sides!(
    sun_keeps_skull_bash_charge,
    sun(SUNNY_DAY, SKULL_BASH, false)
);

fn sleep(side: Side, movement: Move, foe: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [movement, SPLASH]), reserve()],
        mon(SNORLAX, [foe]),
    )?;
    let t = play(
        b.optional_roll_for("BattleCommand_SleepTarget.random_loop", 2),
        side,
        movement,
        foe,
    )?;
    assert_eq!(t.first, side);
    assert!(t.after_first.active(side).charging());
    assert_eq!(
        t.after.active(side).status,
        if foe == SPORE {
            Status::Sleep(3)
        } else {
            Status::Healthy
        }
    );
    assert_eq!(t.after.active(side).charging(), foe != SPORE);
    Ok(())
}

both_sides!(solarbeam_charge_before_spore, sleep(SOLARBEAM, SPORE));

both_sides!(solarbeam_charge_before_splash, sleep(SOLARBEAM, SPLASH));

both_sides!(skull_bash_charge_before_spore, sleep(SKULL_BASH, SPORE));

both_sides!(skull_bash_charge_before_splash, sleep(SKULL_BASH, SPLASH));

both_sides!(razor_wind_charge_before_spore, sleep(RAZOR_WIND, SPORE));

both_sides!(razor_wind_charge_before_splash, sleep(RAZOR_WIND, SPLASH));

both_sides!(sky_attack_charge_before_spore, sleep(SKY_ATTACK, SPORE));

both_sides!(sky_attack_charge_before_splash, sleep(SKY_ATTACK, SPLASH));
