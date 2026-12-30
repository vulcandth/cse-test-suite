use super::*;
use crate::support::sides::builder;

fn field(side: Side, attack: Move, enabled: bool) -> Result<()> {
    let movement = if enabled { attack } else { SPLASH };
    let mut b = builder(side, mon(EEVEE, [PROTECT]), mon(SNORLAX, [movement]))
        .stage(side, Attack, 1)
        .start()?;
    let t = play(&mut b, side, PROTECT, movement)?;
    assert!(t.after_first.active(side).protected());
    let target = t.after.active(side);
    let user = t.after.active(side.other());
    let applied = match attack {
        SPIKES => target.spikes == 1,
        PERISH_SONG => target.perish_count > 0 && user.perish_count > 0,
        SUNNY_DAY => t.after.weather == Weather::Sun,
        RAIN_DANCE => t.after.weather == Weather::Rain,
        SANDSTORM => t.after.weather == Weather::Sandstorm,
        HAIL => t.after.weather == Weather::Hail,
        REFLECT => user.reflect > 0,
        LIGHT_SCREEN => user.light_screen > 0,
        SAFEGUARD => user.safeguard > 0,
        SWORDS_DANCE => user.stage(Attack) == 2,
        SUBSTITUTE => user.behind_substitute(),
        HAZE => target.stage(Attack) == 0,
        CURSE => {
            user.stage(Attack) == 1
                && user.stage(Defense) == 1
                && user.stage(Speed) == -1
                && !target.cursed()
        }
        _ => unreachable!(),
    };
    assert_eq!(applied, enabled);
    Ok(())
}
both_sides!(protect_allows_spikes, field(SPIKES, true));
both_sides!(splash_instead_of_spikes, field(SPIKES, false));
both_sides!(protect_allows_perish_song, field(PERISH_SONG, true));
both_sides!(splash_instead_of_perish_song, field(PERISH_SONG, false));
both_sides!(protect_allows_sunny_day, field(SUNNY_DAY, true));
both_sides!(splash_instead_of_sunny_day, field(SUNNY_DAY, false));
both_sides!(protect_allows_rain_dance, field(RAIN_DANCE, true));
both_sides!(splash_instead_of_rain_dance, field(RAIN_DANCE, false));
both_sides!(protect_allows_sandstorm, field(SANDSTORM, true));
both_sides!(splash_instead_of_sandstorm, field(SANDSTORM, false));
both_sides!(protect_allows_reflect, field(REFLECT, true));
both_sides!(splash_instead_of_reflect, field(REFLECT, false));
both_sides!(protect_allows_light_screen, field(LIGHT_SCREEN, true));
both_sides!(splash_instead_of_light_screen, field(LIGHT_SCREEN, false));
both_sides!(protect_allows_safeguard, field(SAFEGUARD, true));
both_sides!(splash_instead_of_safeguard, field(SAFEGUARD, false));
both_sides!(protect_allows_swords_dance, field(SWORDS_DANCE, true));
both_sides!(splash_instead_of_swords_dance, field(SWORDS_DANCE, false));
both_sides!(protect_allows_substitute, field(SUBSTITUTE, true));
both_sides!(splash_instead_of_substitute, field(SUBSTITUTE, false));
both_sides!(protect_allows_haze, field(HAZE, true));
both_sides!(splash_instead_of_haze, field(HAZE, false));
both_sides!(protect_allows_curse, field(CURSE, true));
both_sides!(splash_instead_of_curse, field(CURSE, false));
gen3_only! {
    both_sides!(protect_allows_hail, field(HAIL, true));
    both_sides!(splash_instead_of_hail, field(HAIL, false));
}
fn ghost(side: Side, shield: Move) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [shield]), mon(GENGAR, [CURSE]))?;
    let t = play(&mut b, side, shield, CURSE)?;
    assert!(t.after.active(side).cursed());
    assert!(t.after.active(side.other()).hp < t.before.active(side.other()).hp);
    Ok(())
}
both_sides!(ghost_curse_reaches_protected_target, ghost(PROTECT));
both_sides!(ghost_curse_without_protect, ghost(ENDURE));

fn trap(side: Side, shield: Move, movement: Move, expected: bool) -> Result<()> {
    let mut b = battle(
        side,
        [mon(EEVEE, [shield]), mon(MEW, [SPLASH])],
        mon(SNORLAX, [movement]),
    )?;
    let t = play(&mut b, side, shield, movement)?;
    assert_eq!(t.after.active(side.other()).mean_look(), expected);
    assert_eq!(b.check_action(side, switch(2)).is_err(), expected);
    Ok(())
}
both_sides!(protect_alone_does_not_trap, trap(PROTECT, SPLASH, false));
both_sides!(
    protect_against_mean_look,
    trap(PROTECT, MEAN_LOOK, crate::GEN == 2),
    ignore_gen3 = "The trapping move bypasses protection. See docs/regressions.md."
);
both_sides!(
    detect_against_mean_look,
    trap(DETECT, MEAN_LOOK, crate::GEN == 2),
    ignore_gen3 = "The trapping move bypasses protection. See docs/regressions.md."
);
both_sides!(endure_against_mean_look, trap(ENDURE, MEAN_LOOK, true));
both_sides!(
    protect_against_spider_web,
    trap(PROTECT, SPIDER_WEB, crate::GEN == 2),
    ignore_gen3 = "The trapping move bypasses protection. See docs/regressions.md."
);
both_sides!(
    detect_against_spider_web,
    trap(DETECT, SPIDER_WEB, crate::GEN == 2),
    ignore_gen3 = "The trapping move bypasses protection. See docs/regressions.md."
);
both_sides!(endure_against_spider_web, trap(ENDURE, SPIDER_WEB, true));
gen3_only! {
    both_sides!(
        protect_against_block,
        trap(PROTECT, BLOCK, crate::GEN == 2),
        ignore_both = "Block bypasses protection. See docs/regressions.md."
    );
    both_sides!(
        detect_against_block,
        trap(DETECT, BLOCK, crate::GEN == 2),
        ignore_both = "Block bypasses protection. See docs/regressions.md."
    );
    both_sides!(endure_against_block, trap(ENDURE, BLOCK, true));
}
fn copy(side: Side, action: Move) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [PROTECT]), mon(DITTO, [action]))?;
    let t = play(&mut b, side, PROTECT, action)?;
    assert_eq!(
        t.after.active(side.other()).transformed(),
        action == TRANSFORM
    );
    Ok(())
}
both_sides!(transform_copies_the_protected_target, copy(TRANSFORM));
both_sides!(ditto_without_transform_stays_the_same, copy(SPLASH));
