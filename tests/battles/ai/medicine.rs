use super::*;

fn pryce(hp: u16) -> Result<Battle> {
    Battle::builder(player(), mon(EEVEE, [DRAGON_RAGE]).hp(hp))
        .trainer(trainer::PRYCE)
        .start()
}

#[test]
fn the_default_trainer_has_no_medicine() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM; 2]);
    Ok(())
}

#[test]
fn pryce_has_one_hyper_potion() -> Result<()> {
    let b = pryce(1)?;
    assert_eq!(b.trainer_items()?, [item::HYPER_POTION, item::NO_ITEM]);
    Ok(())
}

#[test]
fn pryce_heals_a_weak_member() -> Result<()> {
    let mut b = pryce(1)?;
    decision(&mut b, use_item(item::HYPER_POTION))?;
    Ok(())
}

#[test]
fn pryce_attacks_at_full_hp() -> Result<()> {
    let mut b = pryce(130)?;
    decision(&mut b, DRAGON_RAGE)?;
    Ok(())
}

#[test]
fn the_hyper_potion_stops_at_max_hp() -> Result<()> {
    let mut b = pryce(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn a_scripted_attack_skips_the_heal() -> Result<()> {
    let mut b = pryce(1)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.opponent().hp, 1);
    Ok(())
}

#[test]
fn the_hyper_potion_leaves_the_inventory() -> Result<()> {
    let mut b = pryce(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM; 2]);
    Ok(())
}

#[test]
fn the_hyper_potion_stays_after_an_attack() -> Result<()> {
    let mut b = pryce(130)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?[0], item::HYPER_POTION);
    Ok(())
}

#[test]
fn an_item_takes_the_place_of_the_attack() -> Result<()> {
    let mut b = pryce(1)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.before.player.hp, t.after.player.hp);
    Ok(())
}

#[test]
fn without_an_item_the_attack_takes_place() -> Result<()> {
    let mut b = pryce(1)?;
    b.turn(SPLASH, Auto)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.before.player.hp - t.after.player.hp, 40);
    Ok(())
}

#[test]
fn a_full_heal_cures_sleep() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH]).status(Status::Sleep(4)))
        .trainer(trainer::CHUCK)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn chuck_keeps_full_heal_at_full_health() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH]))
        .trainer(trainer::CHUCK)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?[0], item::FULL_HEAL);
    Ok(())
}

fn jasmine(hp: u16) -> Result<Battle> {
    Battle::builder(player(), mon(SNORLAX, [DRAGON_RAGE]).hp(hp))
        .trainer(trainer::JASMINE)
        .start()
}

#[test]
fn jasmine_uses_a_hyper_potion_at_one_hp() -> Result<()> {
    let mut b = jasmine(1)?;
    decision(&mut b, use_item(item::HYPER_POTION))?;
    Ok(())
}

#[test]
fn jasmine_saves_the_hyper_potion_at_full_hp() -> Result<()> {
    let mut b = jasmine(235)?;
    decision(&mut b, DRAGON_RAGE)?;
    Ok(())
}

#[test]
fn the_hyper_potion_restores_200_hp() -> Result<()> {
    let mut b = jasmine(1)?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, 201);
    Ok(())
}

#[test]
fn a_scripted_move_preserves_the_hyper_potion() -> Result<()> {
    let mut b = jasmine(1)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.trainer_items()?[0], item::HYPER_POTION);
    Ok(())
}

#[test]
fn healing_announces_item_use() -> Result<()> {
    let mut b = pryce(1)?;
    b.turn(SPLASH, Auto)?.messages.assert_has("EnemyUsedOnText");
    Ok(())
}

#[test]
fn no_item_message_without_a_heal() -> Result<()> {
    let mut b = pryce(130)?;
    b.turn(SPLASH, Auto)?
        .messages
        .assert_absent("EnemyUsedOnText");
    Ok(())
}

#[test]
fn a_max_potion_fills_the_hp_bar() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1))
        .trainer(trainer::WILL)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn a_max_potion_does_not_cure_burn() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1).status(Status::Burn))
        .trainer(trainer::WILL)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Burn);
    Ok(())
}

#[test]
fn a_full_restore_also_cures_burn() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1).status(Status::Burn))
        .trainer(trainer::RED)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.opponent().status, Status::Healthy);
    Ok(())
}

#[test]
fn one_use_leaves_a_second_full_restore() -> Result<()> {
    let mut b = Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1))
        .trainer(trainer::RED)
        .start()?;
    b.turn(SPLASH, Auto)?;
    assert_eq!(b.trainer_items()?, [item::NO_ITEM, item::FULL_RESTORE]);
    Ok(())
}

#[test]
fn tower_trainers_cannot_use_medicine() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [DRAGON_RAGE]).hp(1))
        .trainer(trainer::PRYCE)
        .tower()
        .start()?;
    decision(&mut b, DRAGON_RAGE)?;
    assert_eq!(b.trainer_items()?, [item::HYPER_POTION, item::NO_ITEM]);
    assert_eq!(b.opponent().hp, 1);
    Ok(())
}

#[test]
fn the_second_slot_can_supply_a_hyper_potion() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [DRAGON_RAGE]).hp(1))
        .trainer(trainer::CLAIR)
        .start()?;
    assert_eq!(b.trainer_items()?, [item::FULL_HEAL, item::HYPER_POTION]);
    decision(&mut b, use_item(item::HYPER_POTION))?;
    assert_eq!(b.trainer_items()?, [item::FULL_HEAL, item::NO_ITEM]);
    Ok(())
}

// A Full Restore should remove the penalty without erasing stage changes.
fn restored(status: Status, stat: Stat, stage: i8) -> Result<()> {
    let build = |condition| {
        Battle::builder(player(), mon(SNORLAX, [SPLASH]).hp(1).status(condition))
            .stage(Opponent, stat, stage)
            .trainer(trainer::RED)
            .start()
    };
    let read = |m: &Active| if stat == Attack { m.attack } else { m.speed };
    let healthy = build(Status::Healthy)?;
    let mut b = build(status)?;
    assert!(read(b.opponent()) < read(healthy.opponent()));
    decision(&mut b, use_item(item::FULL_RESTORE))?;
    assert_eq!(b.opponent().status, Status::Healthy);
    assert_eq!(b.party(Opponent, 1)?.status, Status::Healthy);
    assert_eq!(b.opponent().stage(stat), stage);
    assert_eq!(read(b.opponent()), read(healthy.opponent()));
    Ok(())
}

#[test]
fn full_restore_recovers_attack_from_burn() -> Result<()> {
    restored(Status::Burn, Attack, 0)
}
#[test]
fn full_restore_keeps_an_attack_boost() -> Result<()> {
    restored(Status::Burn, Attack, 2)
}
#[test]
fn full_restore_keeps_an_attack_drop() -> Result<()> {
    restored(Status::Burn, Attack, -1)
}
#[test]
fn full_restore_recovers_speed_from_paralysis() -> Result<()> {
    restored(Status::Paralysis, Speed, 0)
}
#[test]
fn full_restore_keeps_a_speed_boost() -> Result<()> {
    restored(Status::Paralysis, Speed, 2)
}
#[test]
fn full_restore_keeps_a_speed_drop() -> Result<()> {
    restored(Status::Paralysis, Speed, -1)
}

#[test]
fn healing_precedes_the_players_attack() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [DRAGON_RAGE]), mon(EEVEE, [SPLASH]).hp(1))
        .trainer(trainer::PRYCE)
        .start()?;
    let t = b.turn(DRAGON_RAGE, Auto)?;
    assert_eq!(t.first, Opponent);
    assert_eq!(t.after_first.opponent.hp, t.before.opponent.max_hp);
    assert_eq!(t.after.opponent.hp, t.before.opponent.max_hp - 40);
    t.messages
        .assert_order(&["EnemyUsedOnText", "UsedMoveText"]);
    Ok(())
}

#[test]
fn healing_preserves_the_pp_of_the_selected_move() -> Result<()> {
    let mut b = pryce(1)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(
        t.before.opponent.remaining_pp,
        t.after.opponent.remaining_pp
    );
    let next = b.turn(SPLASH, Auto)?;
    assert_eq!(
        next.after.opponent.pp(DRAGON_RAGE),
        t.before.opponent.pp(DRAGON_RAGE) - 1
    );
    Ok(())
}

fn potion_check(roll: u8, use_potion: bool) -> Result<()> {
    let mut b = pryce(45)?;
    b.roll_for("AI_Items.CheckHalfOrQuarterHP", roll);
    let action: Action = if use_potion {
        use_item(item::HYPER_POTION).into()
    } else {
        DRAGON_RAGE.into()
    };
    decision(&mut b, action)?;
    assert_eq!(
        b.opponent().hp,
        if use_potion { b.opponent().max_hp } else { 45 }
    );
    Ok(())
}

#[test]
fn below_the_potion_threshold_at_intermediate_hp() -> Result<()> {
    potion_check(49, true)
}
#[test]
fn at_the_potion_threshold_at_intermediate_hp() -> Result<()> {
    potion_check(50, false)
}
