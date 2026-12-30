use super::*;
use Status::{Healthy, Sleep};
use item::{MINT_BERRY, MIRACLEBERRY, NO_ITEM};

fn timing(
    side: Side,
    status: Status,
    first: bool,
    action: Move,
    item: Item,
    hit: bool,
) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [DREAM_EATER]).hp(20),
        mon(EEVEE, [action]).status(status).item(item).hp(100),
    )
    .stage(side.other(), Speed, if first { 0 } else { 2 })
    .start()?;
    let t = play(&mut b, side, DREAM_EATER, action)?;
    assert_eq!(t.first == side, first);
    assert_eq!(t.hits.len(), usize::from(hit));
    let target = t.after.active(side.other());
    if action == REST {
        assert_eq!(
            target.status,
            if item == NO_ITEM { Sleep(3) } else { Healthy }
        );
        assert_eq!(target.item, NO_ITEM);
    } else if let Sleep(n) = status {
        assert_eq!(target.status, if n == 1 { Healthy } else { Sleep(n - 1) });
    }
    let damage = if hit { t.hits[0].damage() } else { 0 };
    assert_eq!(damage > 1, hit);
    assert_eq!(t.after.active(side).hp, 20 + damage / 2);
    Ok(())
}
both_sides!(
    hits_before_the_target_wakes,
    timing(Sleep(1), true, SPLASH, NO_ITEM, true)
);
both_sides!(
    fails_after_the_target_wakes,
    timing(Sleep(1), false, SPLASH, NO_ITEM, false)
);
both_sides!(
    hits_before_the_last_blocked_turn,
    timing(Sleep(2), true, SPLASH, NO_ITEM, true)
);
both_sides!(
    hits_after_the_last_blocked_turn,
    timing(Sleep(2), false, SPLASH, NO_ITEM, true)
);
both_sides!(
    fails_before_rest,
    timing(Healthy, true, REST, NO_ITEM, false)
);
both_sides!(hits_after_rest, timing(Healthy, false, REST, NO_ITEM, true));
both_sides!(
    fails_when_awake,
    timing(Healthy, true, SPLASH, NO_ITEM, false)
);
fn dark(side: Side, species: Species, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [DREAM_EATER]).hp(20),
        mon(species, [SPLASH]).status(Sleep(3)),
    )?;
    let t = play(&mut b, side, DREAM_EATER, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.active(side).hp > 20, hit);
    Ok(())
}
both_sides!(a_sleeping_dark_type_is_immune, dark(UMBREON, false));
both_sides!(a_sleeping_normal_type_is_not_immune, dark(EEVEE, true));

fn wake(side: Side, item: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [DREAM_EATER]).hp(20),
        mon(JOLTEON, [REST, SPLASH]).item(item).hp(100),
    )?;
    let t = play(&mut b, side, DREAM_EATER, REST)?;
    assert_eq!(t.first, side.other());
    let sleeper = t.after_first.active(side.other());
    assert_eq!(sleeper.status, Sleep(3));
    assert_eq!(sleeper.item, item);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.after.active(side).hp, 20 + t.hits[0].damage() / 2);
    let cured = item != NO_ITEM;
    assert_eq!(
        t.after.active(side.other()).status,
        if cured { Healthy } else { Sleep(3) }
    );
    assert_eq!(t.after.active(side.other()).item, NO_ITEM);
    let next = play(&mut b, side, DREAM_EATER, SPLASH)?;
    assert_eq!(next.hits.len(), usize::from(!cured));
    Ok(())
}
both_sides!(rest_before_mint_berry, wake(MINT_BERRY));
both_sides!(rest_before_miracleberry, wake(MIRACLEBERRY));
both_sides!(rest_without_a_berry, wake(NO_ITEM));
