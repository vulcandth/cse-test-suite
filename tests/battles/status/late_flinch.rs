use super::*;

fn late(side: Side, attack: Move, source: Item, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SWORDS_DANCE]),
        mon(SNORLAX, [attack, SPLASH]).item(source),
    )?;
    let t = play(
        b.optional_roll_for(EFFECT, roll)
            .optional_roll_for("BattleCommand_HeldFlinch", roll),
        side,
        SWORDS_DANCE,
        attack,
    )?;
    assert_eq!(t.first, side);
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).stage(Attack), 2);
    let next = play(&mut b, side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(next.after.active(side).stage(Attack), 4);
    next.messages.assert_absent("Flinched");
    Ok(())
}

both_sides!(headbutt_after_action_on_0, late(HEADBUTT, item::NO_ITEM, 0));

both_sides!(
    headbutt_after_action_on_255,
    late(HEADBUTT, item::NO_ITEM, 255)
);

both_sides!(bite_after_action_on_0, late(BITE, item::NO_ITEM, 0));

both_sides!(bite_after_action_on_255, late(BITE, item::NO_ITEM, 255));

both_sides!(
    hyper_fang_after_action_on_0,
    late(HYPER_FANG, item::NO_ITEM, 0)
);

both_sides!(
    hyper_fang_after_action_on_255,
    late(HYPER_FANG, item::NO_ITEM, 255)
);

both_sides!(stomp_after_action_on_0, late(STOMP, item::NO_ITEM, 0));

both_sides!(stomp_after_action_on_255, late(STOMP, item::NO_ITEM, 255));

both_sides!(twister_after_action_on_0, late(TWISTER, item::NO_ITEM, 0));

both_sides!(
    twister_after_action_on_255,
    late(TWISTER, item::NO_ITEM, 255)
);

both_sides!(
    rock_slide_after_action_on_0,
    late(ROCK_SLIDE, item::NO_ITEM, 0)
);

both_sides!(
    rock_slide_after_action_on_255,
    late(ROCK_SLIDE, item::NO_ITEM, 255)
);

both_sides!(
    kings_rock_after_action_on_0,
    late(TACKLE, item::KINGS_ROCK, 0)
);

both_sides!(
    kings_rock_after_action_on_255,
    late(TACKLE, item::KINGS_ROCK, 255)
);
