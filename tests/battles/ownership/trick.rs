use super::*;

fn exchange(side: Side, own: Item, other: Item, possible: bool, wild: bool) -> Result<()> {
    let setup = builder(
        side,
        mon(MEW, [TRICK]).item(own),
        mon(EEVEE, [SPLASH]).item(other),
    );
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(
        t.before.active(side).pp(TRICK),
        t.after.active(side).pp(TRICK) + 1
    );
    assert_eq!(
        t.after.active(side.other()).hp,
        t.before.active(side.other()).hp
    );
    let swapped = possible && side == Player;
    let a = if swapped { other } else { own };
    let d = if swapped { own } else { other };
    assert_eq!(t.after.active(side).item, a);
    assert_eq!(t.after.active(side.other()).item, d);
    assert_eq!(b.party(Player, 1)?.item, t.after.player.item);
    if !wild {
        assert_eq!(b.party(Opponent, 1)?.item, t.after.opponent.item);
    }
    Ok(())
}

both_sides!(
    exchanges_metal_coat_for_pink_bow,
    exchange(METAL_COAT, PINK_BOW, true, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    takes_the_only_item,
    exchange(NO_ITEM, PINK_BOW, true, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    gives_the_only_item,
    exchange(METAL_COAT, NO_ITEM, true, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(two_empty_slots, exchange(NO_ITEM, NO_ITEM, false, false));
both_sides!(
    mail_cannot_leave_the_user,
    exchange(FLOWER_MAIL, PINK_BOW, false, false)
);
both_sides!(
    mail_cannot_leave_the_target,
    exchange(METAL_COAT, FLOWER_MAIL, false, false)
);
both_sides!(
    cannot_take_mail,
    exchange(NO_ITEM, FLOWER_MAIL, false, false)
);
both_sides!(
    cannot_give_mail,
    exchange(FLOWER_MAIL, NO_ITEM, false, false)
);
both_sides!(
    wild_exchange,
    exchange(METAL_COAT, PINK_BOW, true, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    wild_take,
    exchange(NO_ITEM, PINK_BOW, true, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    wild_give,
    exchange(METAL_COAT, NO_ITEM, true, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    wild_two_empty_slots,
    exchange(NO_ITEM, NO_ITEM, false, true)
);
both_sides!(
    wild_mail_cannot_leave_the_user,
    exchange(FLOWER_MAIL, PINK_BOW, false, true)
);
both_sides!(
    wild_mail_cannot_leave_the_target,
    exchange(METAL_COAT, FLOWER_MAIL, false, true)
);

fn cover(side: Side, user: Move, target: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, SUBSTITUTE, TRICK]).item(METAL_COAT),
        mon(EEVEE, [SPLASH, SUBSTITUTE]).item(PINK_BOW),
    )?;
    play(&mut b, side, user, target)?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(
        t.before.active(side.other()).substitute_hp,
        if target == SUBSTITUTE { 32 } else { 0 }
    );
    assert_eq!(
        t.after.active(side.other()).substitute_hp,
        t.before.active(side.other()).substitute_hp
    );
    let swap = side == Player && target != SUBSTITUTE;
    held(&b, side, if swap { PINK_BOW } else { METAL_COAT })?;
    held(&b, side.other(), if swap { METAL_COAT } else { PINK_BOW })
}

both_sides!(blocked_by_a_substitute, cover(SPLASH, SUBSTITUTE));
both_sides!(
    without_a_substitute,
    cover(SPLASH, SPLASH),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    from_behind_a_substitute,
    cover(SUBSTITUTE, SPLASH),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);

fn give(side: Side, supply: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRICK]).item(supply),
        mon(EEVEE, [SPLASH]).item(METAL_COAT).hp(65),
    )?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    let swapped = side == Player;
    let eat = swapped && supply == BERRY;
    assert_eq!(t.after.active(side.other()).hp, if eat { 75 } else { 65 });
    held(&b, side, if swapped { METAL_COAT } else { supply })?;
    held(
        &b,
        side.other(),
        if eat {
            NO_ITEM
        } else if swapped {
            supply
        } else {
            METAL_COAT
        },
    )
}

both_sides!(
    a_received_berry_heals_at_half,
    give(BERRY),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    a_received_everstone_cannot_heal,
    give(EVERSTONE),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);

fn leave(other: Item, bench: bool) -> Result<()> {
    let mut b = Battle::wild(
        [
            mon(MEW, [TRICK]).item(METAL_COAT),
            mon(JOLTEON, [SPLASH]).item(EVERSTONE),
        ],
        mon(EEVEE, [SPLASH]).item(other),
    )?;
    b.turn(TRICK, SPLASH)?;
    if bench {
        b.turn(switch(2), SPLASH)?;
    }
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    assert_eq!(
        b.party(Player, 1)?.item,
        if other == FLOWER_MAIL {
            METAL_COAT
        } else {
            other
        }
    );
    assert_eq!(b.party(Player, 2)?.item, EVERSTONE);
    Ok(())
}

gen3_regression! {
    "Trick does not exchange the held items. See docs/regressions.md.",
    #[test]
    fn escape_active_after_swap() -> Result<()> {
        leave(PINK_BOW,false)
    }
}

gen3_regression! {
    "Trick does not exchange the held items. See docs/regressions.md.",
    #[test]
    fn escape_active_after_gift() -> Result<()> {
        leave(NO_ITEM,false)
    }
}

#[test]
fn escape_active_mail() -> Result<()> {
    leave(FLOWER_MAIL, false)
}

gen3_regression! {
    "Trick does not exchange the held items. See docs/regressions.md.",
    #[test]
    fn escape_benched_after_swap() -> Result<()> {
        leave(PINK_BOW,true)
    }
}

gen3_regression! {
    "Trick does not exchange the held items. See docs/regressions.md.",
    #[test]
    fn escape_benched_after_gift() -> Result<()> {
        leave(NO_ITEM,true)
    }
}

#[test]
fn escape_benched_mail() -> Result<()> {
    leave(FLOWER_MAIL, true)
}

fn take(side: Side, hp: u16, first: bool) -> Result<()> {
    let target = if first { SNORLAX } else { JOLTEON };
    let mut b = battle(
        side,
        mon(MEW, [TRICK]).hp(hp),
        mon(target, [SPLASH]).item(BERRY),
    )?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(t.first == side, first);
    assert_eq!(t.before_residual.active(side).hp, hp);
    let eat = side == Player && hp <= 87;
    assert_eq!(t.after.active(side).hp, hp + if eat { 10 } else { 0 });
    held(
        &b,
        side,
        if side == Player && !eat {
            BERRY
        } else {
            NO_ITEM
        },
    )?;
    held(
        &b,
        side.other(),
        if side == Player { NO_ITEM } else { BERRY },
    )
}

fn drum(side: Side, supply: Item, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRICK]).item(supply),
        mon(SNORLAX, [BELLY_DRUM]).hp(hp),
    )?;
    let t = play(&mut b, side, TRICK, BELLY_DRUM)?;
    assert_eq!(t.first, side);
    let target = side.other();
    assert_eq!(t.after_first.active(target).hp, hp);
    let used = hp > 117;
    assert_eq!(
        t.after.active(target).stage(Attack),
        if used { 6 } else { 0 }
    );
    let final_hp = if used { hp - 117 } else { hp };
    let gain = if side == Player {
        match supply {
            BERRY => 10,
            item::GOLD_BERRY => 30,
            _ => 0,
        }
    } else {
        0
    };
    assert_eq!(t.after.active(target).hp, final_hp + gain);
    held(&b, side, if side == Player { NO_ITEM } else { supply })?;
    held(
        &b,
        target,
        if side == Player && gain == 0 {
            supply
        } else {
            NO_ITEM
        },
    )
}

fn cure(side: Side, supply: Item, status: Status, matches: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRICK]).item(supply),
        mon(SNORLAX, [CURSE]).status(status),
    )?;
    let t = play(&mut b, side, TRICK, CURSE)?;
    assert_eq!(t.first, side);
    let target = side.other();
    let cured = matches && side == Player;
    assert_eq!(
        t.after_first.active(target).status,
        if cured { Status::Healthy } else { status }
    );
    let acts = cured || !matches!(status, Status::Sleep(_));
    assert_eq!(t.after.active(target).stage(Attack), i8::from(acts));
    held(&b, side, if side == Player { NO_ITEM } else { supply })?;
    held(
        &b,
        target,
        if side == Player && !cured {
            supply
        } else {
            NO_ITEM
        },
    )
}

both_sides!(
    mint_wakes_the_recipient_for_curse,
    cure(item::MINT_BERRY, Status::Sleep(3), true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    ice_berry_cannot_wake_the_recipient,
    cure(item::ICE_BERRY, Status::Sleep(3), false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    ice_berry_cures_a_burn,
    cure(item::ICE_BERRY, Status::Burn, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    ice_berry_cannot_cure_poison,
    cure(item::ICE_BERRY, Status::Poison, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    taking_a_berry_at_half_moving_first,
    take(87, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    taking_a_berry_at_half_moving_last,
    take(87, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    taking_a_berry_above_half_moving_first,
    take(88, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    taking_a_berry_above_half_moving_last,
    take(88, false),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    berry_before_belly_drum_at_117,
    drum(BERRY, 117),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    berry_before_belly_drum_at_118,
    drum(BERRY, 118),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    gold_berry_before_belly_drum_at_117,
    drum(item::GOLD_BERRY, 117),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    gold_berry_before_belly_drum_at_118,
    drum(item::GOLD_BERRY, 118),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    metal_coat_before_belly_drum_at_117,
    drum(METAL_COAT, 117),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    metal_coat_before_belly_drum_at_118,
    drum(METAL_COAT, 118),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);

// A swap of two identical items is invisible in the final inventory.
// Compare the feedback to the same turn with two empty slots, without
// prescribing the label or wording of a future CSE success message.
fn feedback(side: Side, item: Item, allowed: bool) -> Result<()> {
    let messages = |both| -> Result<Messages> {
        let mut b = battle(
            side,
            mon(MEW, [TRICK]).item(both),
            mon(EEVEE, [SPLASH]).item(both),
        )?;
        let t = play(&mut b, side, TRICK, SPLASH)?;
        held(&b, side, both)?;
        held(&b, side.other(), both)?;
        Ok(t.messages)
    };
    let distinct = messages(item)?.as_slice() != messages(NO_ITEM)?.as_slice();
    let succeeds = side == Player && allowed;
    assert_eq!(distinct, succeeds);
    Ok(())
}

both_sides!(
    matching_coats_can_be_swapped,
    feedback(METAL_COAT, true),
    ignore_gen3_player = "Trick does not exchange the held items. See docs/regressions.md."
);
both_sides!(
    matching_letters_cannot_be_swapped,
    feedback(FLOWER_MAIL, false)
);
