use super::*;
use item::{BURNT_BERRY, MINT_BERRY, MIRACLEBERRY, NO_ITEM};

fn heal(side: Side, status: Status, full: bool) -> Result<()> {
    let mut user = mon(EEVEE, [REST]).status(status);
    if !full {
        user = user.hp(1);
    }
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]).level(5))?;
    let t = play(&mut b, side, REST, SPLASH)?;
    let before = t.before.active(side);
    let after = t.after.active(side);
    assert_eq!(before.status, status);
    assert_eq!(after.status, if full { status } else { Sleep(3) });
    assert_eq!(after.pp(REST), before.pp(REST) - 1);
    if !full {
        assert_eq!(after.hp, before.max_hp);
        let member = b.party(side, 1)?;
        assert_eq!(member.status, Sleep(3));
        assert_eq!(member.hp, before.max_hp);
    }
    Ok(())
}

both_sides!(one_hp_with_healthy, heal(Healthy, false));
both_sides!(full_hp_keeps_healthy, heal(Healthy, true));

both_sides!(one_hp_with_paralysis, heal(Paralysis, false));
both_sides!(full_hp_keeps_paralysis, heal(Paralysis, true));

both_sides!(one_hp_with_burn, heal(Burn, false));
both_sides!(full_hp_keeps_burn, heal(Burn, true));

both_sides!(one_hp_with_poison, heal(Poison, false));
both_sides!(full_hp_keeps_poison, heal(Poison, true));

both_sides!(one_hp_with_toxic, heal(Toxic, false));
both_sides!(full_hp_keeps_toxic, heal(Toxic, true));

fn berry(side: Side, item: Item, cures: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [REST]).hp(1).item(item),
        mon(MAGIKARP, [SPLASH]),
    )?;
    let t = play(&mut b, side, REST, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.status, if cures { Healthy } else { Sleep(3) });
    assert_eq!(after.hp, after.max_hp);
    crate::support::sides::held(&b, side, if cures { NO_ITEM } else { item })
}
both_sides!(mint_berry_cures_rest, berry(MINT_BERRY, true));
both_sides!(miracleberry_cures_rest, berry(MIRACLEBERRY, true));
both_sides!(
    burnt_berry_leaves_the_user_asleep,
    berry(BURNT_BERRY, false)
);
both_sides!(no_item_leaves_the_user_asleep, berry(NO_ITEM, false));

fn asleep(side: Side, action: Move, ticks: u8, works: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [REST, SLEEP_TALK]).hp(1).status(Sleep(ticks)),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, action, SPLASH)?;
    let after = t.after.active(side);
    assert_eq!(after.hp, if works { after.max_hp } else { 1 });
    assert_eq!(
        after.status,
        if works { Sleep(3) } else { Sleep(ticks - 1) }
    );
    Ok(())
}
both_sides!(
    sleep_talk_resets_rest_only_on_core,
    asleep(SLEEP_TALK, 3, crate::GEN == 2),
    ignore_gen3 = "Sleep Talk can restart Rest on Gen3. See docs/regressions.md."
);
both_sides!(sleep_blocks_a_direct_rest, asleep(REST, 3, false));
both_sides!(rest_works_on_the_wake_turn, asleep(REST, 1, true));
