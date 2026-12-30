use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};
use item::{
    BITTER_BERRY, BURNT_BERRY, ICE_BERRY, MINT_BERRY, MIRACLEBERRY, NO_ITEM, PRZCUREBERRY,
    PSNCUREBERRY,
};

// Test a faster attacker separately from items::*, where the holder
// has already taken its action. The item should allow a move this turn.
fn cure(
    side: Side,
    movement: Move,
    berry: Item,
    expected: Status,
    confused: bool,
    eaten: bool,
) -> Result<()> {
    let user = mon(EEVEE, [SPLASH]).level(55).item(berry);
    let other = mon(AERODACTYL, [movement]).level(40);
    let mut b = battle(side, user, other)?;
    if matches!(movement, ICE_BEAM | POISON_STING | FIRE_PUNCH) {
        b.effect_roll(side.other(), 0);
    }
    if movement == SING {
        b.roll_for("BattleCommand_SleepTarget.random_loop", 2);
    }
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side.other());
    let holder = t.after_first.active(side);
    assert_eq!(holder.status, expected);
    assert_eq!(holder.confused(), confused);
    let kept = if eaten { NO_ITEM } else { berry };
    assert_eq!(holder.item, kept);
    if eaten {
        assert_eq!(
            t.after.active(side).pp(SPLASH),
            t.before.active(side).pp(SPLASH) - 1
        );
        assert_eq!(t.after.active(side).status, Healthy);
    }
    held(&b, side, kept)
}

macro_rules! status_cure {
    ($name:ident,$attack:ident,$status:expr,$item:ident,$other:ident) => {
        mod $name {
            use super::*;
            both_sides!(matching_berry, cure($attack, $item, Healthy, false, true));
            both_sides!(
                miracleberry,
                cure($attack, MIRACLEBERRY, Healthy, false, true)
            );
            both_sides!(
                unrelated_berry,
                cure($attack, $other, $status, false, false)
            );
            both_sides!(no_item, cure($attack, NO_ITEM, $status, false, false));
        }
    };
}
status_cure!(burn, FIRE_PUNCH, Burn, ICE_BERRY, BURNT_BERRY);
status_cure!(freeze, ICE_BEAM, Freeze, BURNT_BERRY, ICE_BERRY);
status_cure!(
    paralysis,
    THUNDER_WAVE,
    Paralysis,
    PRZCUREBERRY,
    PSNCUREBERRY
);
status_cure!(sleep, SING, Sleep(3), MINT_BERRY, PRZCUREBERRY);
status_cure!(poison, POISONPOWDER, Poison, PSNCUREBERRY, MINT_BERRY);
status_cure!(poison_sting, POISON_STING, Poison, PSNCUREBERRY, MINT_BERRY);
status_cure!(bad_poison, TOXIC, Toxic, PSNCUREBERRY, MINT_BERRY);

mod confusion {
    use super::*;
    both_sides!(
        matching_berry,
        cure(CONFUSE_RAY, BITTER_BERRY, Healthy, false, true)
    );
    both_sides!(
        miracleberry,
        cure(CONFUSE_RAY, MIRACLEBERRY, Healthy, false, true)
    );
    both_sides!(
        unrelated_berry,
        cure(CONFUSE_RAY, MINT_BERRY, Healthy, true, false)
    );
    both_sides!(no_item, cure(CONFUSE_RAY, NO_ITEM, Healthy, true, false));
}

fn repeat(side: Side, berry: Item) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [SPLASH]).item(berry), mon(MACHOP, [TOXIC]))?;
    let first = play(&mut b, side, SPLASH, TOXIC)?;
    assert_eq!(first.after.active(side).status, Healthy);
    held(&b, side, NO_ITEM)?;
    let second = play(&mut b, side, SPLASH, TOXIC)?;
    assert_eq!(second.after.active(side).status, Toxic);
    held(&b, side, NO_ITEM)
}
both_sides!(psncureberry_works_once, repeat(PSNCUREBERRY));
both_sides!(miracleberry_works_once, repeat(MIRACLEBERRY));
