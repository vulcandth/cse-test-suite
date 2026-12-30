use super::*;
fn growth(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [setup, GROWTH]), mon(EEVEE, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, GROWTH, SPLASH)?;
    assert_eq!(t.before.weather, condition(setup));
    let user = t.after.active(side);
    assert_eq!(user.stage(Attack), 0);
    assert_eq!(user.stage(SpAttack), 1);
    Ok(())
}
both_sides!(growth_in_clear, growth(SPLASH));
both_sides!(growth_in_sun, growth(SUNNY_DAY));
both_sides!(growth_in_rain, growth(RAIN_DANCE));
both_sides!(growth_in_sand, growth(SANDSTORM));
gen3_only! {
    both_sides!(growth_in_hail, growth(HAIL));
}
