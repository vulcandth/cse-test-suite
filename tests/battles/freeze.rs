use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

use Status::{Freeze, Healthy};

// All choices except the natural thaw roll are deterministic here.
fn thaw(side: Side, roll: u8, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SWORDS_DANCE]).status(Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, SWORDS_DANCE, SPLASH)?;
    assert_eq!(t.after.active(side).status, expected);
    assert_eq!(b.party(side, 1)?.status, expected);
    Ok(())
}
both_sides!(zero_thaws_the_user, thaw(0, Healthy));
both_sides!(last_core_thaw, thaw(24, Healthy));
both_sides!(
    first_core_failure,
    thaw(25, if crate::GEN == 2 { Freeze } else { Healthy }),
    ignore_gen3 = "Gen3 uses the Core thaw chance at the end of a turn. See docs/regressions.md."
);
both_sides!(
    inside_the_gen3_thaw_range,
    thaw(49, if crate::GEN == 2 { Freeze } else { Healthy }),
    ignore_gen3 = "Gen3 uses the Core thaw chance at the end of a turn. See docs/regressions.md."
);
both_sides!(above_the_gen3_thaw_range, thaw(52, Freeze));
both_sides!(highest_roll_keeps_the_user_frozen, thaw(255, Freeze));

fn act(side: Side, roll: u8, can_move: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SWORDS_DANCE]).status(Freeze),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(b.rolls([roll]), side, SWORDS_DANCE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), if can_move { 2 } else { 0 });
    assert_eq!(
        user.pp(SWORDS_DANCE),
        t.before.active(side).pp(SWORDS_DANCE) - u8::from(can_move)
    );
    assert_eq!(t.messages.has("FrozenSolidText"), !can_move);
    Ok(())
}
both_sides!(
    thaw_allows_an_immediate_action_only_in_gen3,
    act(0, crate::GEN == 3),
    ignore_gen3 = "Gen3 uses the Core thaw chance at the end of a turn. See docs/regressions.md."
);
both_sides!(freeze_stops_pp_use, act(255, false));

fn fresh(side: Side, setup: Move, ice: Move, roll: u8, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [setup, ice]).level(40),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(b.effect_roll(side, roll), side, ice, SPLASH)?;
    assert_eq!(t.after_first.active(side.other()).status, expected);
    assert_eq!(t.after.active(side.other()).status, expected);
    Ok(())
}

both_sides!(
    ice_beam_after_splash_on_0,
    fresh(SPLASH, ICE_BEAM, 0, Freeze)
);

both_sides!(
    ice_beam_after_sunny_day_on_0,
    fresh(SUNNY_DAY, ICE_BEAM, 0, Healthy)
);

both_sides!(
    ice_beam_after_rain_dance_on_0,
    fresh(RAIN_DANCE, ICE_BEAM, 0, Freeze)
);

both_sides!(
    ice_beam_after_splash_on_255,
    fresh(SPLASH, ICE_BEAM, 255, Healthy)
);

both_sides!(
    ice_punch_after_splash_on_0,
    fresh(SPLASH, ICE_PUNCH, 0, Freeze)
);

both_sides!(
    ice_punch_after_sunny_day_on_0,
    fresh(SUNNY_DAY, ICE_PUNCH, 0, Healthy)
);

both_sides!(
    ice_punch_after_rain_dance_on_0,
    fresh(RAIN_DANCE, ICE_PUNCH, 0, Freeze)
);

both_sides!(
    ice_punch_after_splash_on_255,
    fresh(SPLASH, ICE_PUNCH, 255, Healthy)
);

both_sides!(
    blizzard_after_splash_on_0,
    fresh(SPLASH, BLIZZARD, 0, Freeze)
);

both_sides!(
    blizzard_after_sunny_day_on_0,
    fresh(SUNNY_DAY, BLIZZARD, 0, Healthy)
);

both_sides!(
    blizzard_after_rain_dance_on_0,
    fresh(RAIN_DANCE, BLIZZARD, 0, Freeze)
);

both_sides!(
    blizzard_after_splash_on_255,
    fresh(SPLASH, BLIZZARD, 255, Healthy)
);

both_sides!(
    powder_snow_after_splash_on_0,
    fresh(SPLASH, POWDER_SNOW, 0, Freeze)
);

both_sides!(
    powder_snow_after_sunny_day_on_0,
    fresh(SUNNY_DAY, POWDER_SNOW, 0, Healthy)
);

both_sides!(
    powder_snow_after_rain_dance_on_0,
    fresh(RAIN_DANCE, POWDER_SNOW, 0, Freeze)
);

both_sides!(
    powder_snow_after_splash_on_255,
    fresh(SPLASH, POWDER_SNOW, 255, Healthy)
);
