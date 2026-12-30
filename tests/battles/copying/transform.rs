use super::*;
use item::{METAL_COAT, PINK_BOW};

fn user() -> Mon {
    mon(DITTO, [TRANSFORM, SPLASH])
        .item(PINK_BOW)
        .hp(40)
        .level(44)
        .pp(TRANSFORM, 4)
}

fn target() -> Mon {
    mon(JOLTEON, [SPLASH, THUNDERSHOCK, SKETCH])
        .level(55)
        .item(METAL_COAT)
        .pp_ups(THUNDERSHOCK, 2)
        .pp(THUNDERSHOCK, 2)
        .pp(SPLASH, 8)
}

fn copy(side: Side, choice: Move) -> Result<(Battle, Turn)> {
    let mut b = battle(side, user(), target())?;
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(t.after.active(side).transformed(), choice == TRANSFORM);
    Ok((b, t))
}

fn species(side: Side, choice: Move, expected: Species) -> Result<()> {
    let (_, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).species, expected);
    Ok(())
}

fn types(side: Side, choice: Move, expected: Type) -> Result<()> {
    let (_, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).types, [expected; 2]);
    Ok(())
}

fn hp(side: Side, choice: Move) -> Result<()> {
    let (_, t) = copy(side, choice)?;
    let a = t.after.active(side);
    assert_eq!(a.hp, 40);
    assert_eq!(a.max_hp, t.before.active(side).max_hp);
    assert_ne!(a.max_hp, t.before.active(side.other()).max_hp);
    Ok(())
}

fn level(side: Side, choice: Move) -> Result<()> {
    let (_, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).level, 44);
    Ok(())
}

fn item(side: Side, choice: Move) -> Result<()> {
    let (b, _) = copy(side, choice)?;
    held(&b, side, PINK_BOW)?;
    held(&b, side.other(), METAL_COAT)
}

fn poison(side: Side, choice: Move, owner: bool) -> Result<()> {
    let (start, other) = if owner {
        (Status::Poison, Status::Healthy)
    } else {
        (Status::Healthy, Status::Poison)
    };
    let mut b = battle(side, user().status(start), target().status(other))?;
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(t.after.active(side).status, start);
    assert_eq!(t.after.active(side.other()).status, other);
    Ok(())
}

fn stats(side: Side, choice: Move) -> Result<()> {
    let (_, t) = copy(side, choice)?;
    let values = |p: &Active| [p.attack, p.defense, p.speed, p.sp_attack, p.sp_defense];
    let original = values(t.before.active(side));
    let target = values(t.before.active(side.other()));
    assert_ne!(original, target);
    assert_eq!(
        values(t.after.active(side)),
        if choice == TRANSFORM {
            target
        } else {
            original
        }
    );
    Ok(())
}

fn stages(side: Side, choice: Move) -> Result<()> {
    let axes = [
        Attack, Defense, Speed, SpAttack, SpDefense, Accuracy, Evasion,
    ];
    let first = [-2, 2, 3, -3, 4, -1, 2];
    let second = [3, -1, 1, 4, -2, 1, -2];
    let mut setup = builder(side, user(), target());
    for (i, stat) in axes.iter().enumerate() {
        setup = setup
            .stage(side, *stat, first[i])
            .stage(side.other(), *stat, second[i]);
    }
    let mut b = setup.start()?;
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(axes.map(|s| t.before.active(side).stage(s)), first);
    assert_eq!(
        axes.map(|s| t.after.active(side).stage(s)),
        if choice == TRANSFORM { second } else { first }
    );
    assert_eq!(axes.map(|s| t.after.active(side.other()).stage(s)), second);
    Ok(())
}

fn moves(side: Side, choice: Move, expected: [Move; 4]) -> Result<()> {
    let (b, t) = copy(side, choice)?;
    assert_eq!(t.after.active(side).moves, expected);
    let menu = b.fight_menu(side)?;
    let available = expected
        .into_iter()
        .filter(|&m| m != NO_MOVE)
        .map(Action::Move)
        .collect::<Vec<_>>();
    assert_eq!(menu.actions, available);
    Ok(())
}

fn remaining(side: Side, pp: u8) -> Result<()> {
    let mut b = battle(
        side,
        user(),
        mon(JOLTEON, [SPLASH, THUNDERSHOCK]).pp(THUNDERSHOCK, pp),
    )?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side.other()).pp(THUNDERSHOCK), pp);
    assert_eq!(t.after.active(side).pp(THUNDERSHOCK), 5);
    Ok(())
}

fn copied_pp(side: Side, movement: Move, expected: u8) -> Result<()> {
    let mut b = battle(side, user(), mon(JOLTEON, [SPLASH, movement]))?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side).remaining_pp, [5, expected, 0, 0]);
    Ok(())
}

fn pp_ups(side: Side, ups: u8) -> Result<()> {
    let mut b = battle(
        side,
        user(),
        mon(JOLTEON, [SPLASH, THUNDERSHOCK]).pp_ups(THUNDERSHOCK, ups),
    )?;
    let t = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(t.after.active(side.other()).pp_ups(THUNDERSHOCK), ups);
    assert_eq!(t.after.active(side).pp_ups(THUNDERSHOCK), 0);
    Ok(())
}

fn party(side: Side, choice: Move, expected: u8) -> Result<()> {
    let (b, t) = copy(side, choice)?;
    let record = b.party(side, 1)?;
    assert_eq!(record.species, DITTO);
    assert_eq!(record.moves, [TRANSFORM, SPLASH, NO_MOVE, NO_MOVE]);
    assert_eq!(record.pp(TRANSFORM), expected);
    assert_eq!(
        record.pp(SPLASH),
        t.before.active(side).pp(SPLASH) - u8::from(choice == SPLASH)
    );
    Ok(())
}

fn return_to_field(side: Side, leave: bool, expected: Species) -> Result<()> {
    let mut b = battle(side, [user(), mon(EEVEE, [SPLASH])], target())?;
    let first = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert!(first.after.active(side).transformed());
    if leave {
        play(&mut b, side, switch(2), SPLASH)?;
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        b.turn(SPLASH, SPLASH)?;
        b.turn(SPLASH, SPLASH)?;
    }
    let a = b.state().active(side);
    assert_eq!(a.species, expected);
    assert_eq!(a.transformed(), !leave);
    assert_eq!(
        a.moves,
        if leave {
            first.before.active(side).moves
        } else {
            first.after.active(side).moves
        }
    );
    Ok(())
}

fn pp_on_return(side: Side, choice: Move) -> Result<()> {
    let mut b = battle(side, [user(), mon(EEVEE, [SPLASH])], target())?;
    let initial = b.state().active(side).pp(SPLASH);
    play(&mut b, side, choice, SPLASH)?;
    let t = b.turn(SPLASH, SPLASH)?;
    let copied = choice == TRANSFORM;
    let expected = if copied { initial } else { initial - 2 };
    assert_eq!(
        t.after.active(side).pp(SPLASH),
        if copied { 4 } else { expected }
    );
    play(&mut b, side, switch(2), SPLASH)?;
    play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(b.state().active(side).pp(SPLASH), expected);
    assert_eq!(
        b.state().active(side).pp(TRANSFORM),
        if copied { 3 } else { 4 }
    );
    Ok(())
}

fn target_action(side: Side, choice: Move, expected: bool) -> Result<()> {
    let mut b = battle(side, user(), mon(MEW, [choice]))?;
    let t = play(&mut b, side, TRANSFORM, choice)?;
    assert_eq!(t.first, side.other());
    let target = t.after_first.active(side.other());
    assert_eq!(target.charging(), matches!(choice, FLY | DIG | DIVE));
    assert_eq!(
        b.party(side.other(), 1)?.pp(choice) + 1,
        t.before.active(side.other()).pp(choice)
    );
    assert_eq!(target.airborne(), choice == FLY);
    assert_eq!(target.underground(), choice == DIG);
    assert_eq!(target.substitute_hp > 0, choice == SUBSTITUTE);
    assert_eq!(target.transformed(), choice == TRANSFORM);
    assert_eq!(t.after.active(side).transformed(), expected);
    assert_eq!(t.after.active(side).substitute_hp, 0);
    Ok(())
}

fn second_copy(side: Side, choice: Move) -> Result<()> {
    let mew = mon(MEW, [TRANSFORM, DEFENSE_CURL]);
    let mut b = battle(side, mew.clone(), [mew, target()])?;
    let first = play(&mut b, side, choice, DEFENSE_CURL)?;
    assert_eq!(first.after.active(side).transformed(), choice == TRANSFORM);
    let t = play(&mut b, side, TRANSFORM, switch(2))?;
    assert_eq!(t.after_first.active(side.other()).species, JOLTEON);
    assert_eq!(t.after.active(side).species, JOLTEON);
    assert_eq!(
        t.after.active(side).moves,
        [SPLASH, THUNDERSHOCK, SKETCH, NO_MOVE]
    );
    Ok(())
}

fn victory(choice: Move, movement: Move, cost: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [DEFENSE_CURL, TRANSFORM, TACKLE]),
        mon(JOLTEON, [SPLASH, QUICK_ATTACK]).hp(1),
    )?;
    let initial = b.player().pp(TACKLE);
    b.turn(choice, SPLASH)?;
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    let record = b.party(Player, 1)?;
    assert_eq!(record.species, MEW);
    assert_eq!(record.moves, [DEFENSE_CURL, TRANSFORM, TACKLE, NO_MOVE]);
    assert_eq!(record.pp(TACKLE), initial - cost);
    Ok(())
}

both_sides!(copies_the_species, species(TRANSFORM, JOLTEON));
both_sides!(splash_keeps_the_original_species, species(SPLASH, DITTO));
both_sides!(copies_the_electric_type, types(TRANSFORM, types::ELECTRIC));
both_sides!(splash_keeps_the_normal_type, types(SPLASH, types::NORMAL));
both_sides!(keeps_current_and_maximum_hp, hp(TRANSFORM));
both_sides!(splash_keeps_current_and_maximum_hp, hp(SPLASH));
both_sides!(keeps_the_users_level, level(TRANSFORM));
both_sides!(splash_keeps_the_users_level, level(SPLASH));
both_sides!(keeps_the_users_item, item(TRANSFORM));
both_sides!(splash_keeps_the_users_item, item(SPLASH));
both_sides!(keeps_poison_on_the_user, poison(TRANSFORM, true));
both_sides!(splash_keeps_poison_on_the_user, poison(SPLASH, true));
both_sides!(cannot_copy_poison, poison(TRANSFORM, false));
both_sides!(splash_does_not_copy_poison, poison(SPLASH, false));
both_sides!(copies_all_five_battle_stats, stats(TRANSFORM));
both_sides!(splash_keeps_the_five_original_stats, stats(SPLASH));
both_sides!(replaces_all_seven_stat_stages, stages(TRANSFORM));
both_sides!(splash_keeps_all_seven_stat_stages, stages(SPLASH));
both_sides!(
    copies_all_move_slots,
    moves(TRANSFORM, [SPLASH, THUNDERSHOCK, SKETCH, NO_MOVE])
);
both_sides!(
    splash_keeps_all_move_slots,
    moves(SPLASH, [TRANSFORM, SPLASH, NO_MOVE, NO_MOVE])
);
both_sides!(a_move_with_no_pp_gets_five, remaining(0));
both_sides!(a_move_with_ten_pp_gets_five, remaining(10));
both_sides!(sketch_gets_only_one_pp, copied_pp(SKETCH, 1));
both_sides!(growl_gets_five_pp, copied_pp(GROWL, 5));
both_sides!(three_pp_ups_do_not_transfer, pp_ups(3));
both_sides!(a_move_without_pp_ups_stays_at_zero, pp_ups(0));
both_sides!(the_party_spends_one_transform_pp, party(TRANSFORM, 3));
both_sides!(splash_keeps_the_original_transform_pp, party(SPLASH, 4));
both_sides!(a_switch_restores_ditto, return_to_field(true, DITTO));
both_sides!(
    staying_in_preserves_the_copy,
    return_to_field(false, JOLTEON)
);
both_sides!(copied_splash_costs_no_original_pp, pp_on_return(TRANSFORM));
both_sides!(the_original_splash_costs_pp_each_turn, pp_on_return(SPLASH));
both_sides!(cannot_copy_an_airborne_target, target_action(FLY, false));
both_sides!(cannot_copy_an_underground_target, target_action(DIG, false));
both_sides!(protect_allows_the_copy, target_action(PROTECT, true));
both_sides!(
    can_copy_through_a_substitute,
    target_action(SUBSTITUTE, true)
);
both_sides!(
    cannot_copy_a_transformed_target,
    target_action(TRANSFORM, false)
);
both_sides!(can_copy_an_unchanged_target, target_action(SPLASH, true));
both_sides!(can_transform_twice, second_copy(TRANSFORM));
both_sides!(can_transform_on_the_second_turn, second_copy(DEFENSE_CURL));

gen3_only! {
    both_sides!(
        cannot_copy_a_diving_target,
        target_action(DIVE, false),
        ignore_gen3 =
            "Transform can copy a target on the first turn of Dive. See docs/regressions.md."
    );
}

#[test]
fn a_trainer_victory_keeps_the_original_moves() -> Result<()> {
    victory(TRANSFORM, QUICK_ATTACK, 0)
}

#[test]
fn a_trainer_victory_preserves_the_cost_of_an_original_move() -> Result<()> {
    victory(DEFENSE_CURL, TACKLE, 1)
}

gen3_only! {
    fn extended(side: Side, species: Species, movement: Move) -> Result<()> {
        let mut b = battle(
            side,
            user(),
            mon(species, [SPLASH, THUNDERSHOCK, SKETCH, movement]),
        )?;
        let t = play(&mut b, side, TRANSFORM, SPLASH)?;
        let a = t.after.active(side);
        assert_eq!(a.species, species);
        assert_eq!(a.moves, [SPLASH, THUNDERSHOCK, SKETCH, movement]);
        assert_eq!(a.remaining_pp, [5, 5, 1, 5]);
        let t = play(&mut b, side, movement, SPLASH)?;
        assert_eq!(t.hits.len(), 1);
        assert_eq!(t.hits[0].movement, movement);
        assert_eq!(t.after.active(side).pp(movement), 4);
        let record = b.party(side, 1)?;
        assert_eq!(record.species, DITTO);
        assert_eq!(record.moves, [TRANSFORM, SPLASH, NO_MOVE, NO_MOVE]);
        Ok(())
    }

    both_sides!(
        extended_species_and_last_move,
        extended(SWAMPERT, WATER_PULSE)
    );
    both_sides!(
        extended_species_with_an_early_move,
        extended(SWAMPERT, WATER_GUN)
    );
    both_sides!(early_species_and_last_move, extended(VAPOREON, WATER_PULSE));
    both_sides!(early_species_and_move, extended(VAPOREON, WATER_GUN));
}
