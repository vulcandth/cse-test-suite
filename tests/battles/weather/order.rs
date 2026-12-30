use super::*;
fn replace(side: Side, first: Move, last: Move) -> Result<()> {
    let mut b = battle(side, mon(JOLTEON, [first]), mon(SNORLAX, [last]))?;
    let t = play(&mut b, side, first, last)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.weather, condition(first));
    assert_eq!(t.before_residual.weather, condition(last));
    assert_eq!(t.after.weather, condition(last));
    assert_eq!(t.after.weather_turns, 4);
    for s in [Player, Opponent] {
        let mon = t.before_residual.active(s);
        assert_eq!(mon.hp - t.after.active(s).hp, tick(last, mon.max_hp));
    }
    Ok(())
}
both_sides!(rain_overwrites_faster_sun, replace(SUNNY_DAY, RAIN_DANCE));
both_sides!(sand_overwrites_faster_sun, replace(SUNNY_DAY, SANDSTORM));
both_sides!(sun_overwrites_faster_rain, replace(RAIN_DANCE, SUNNY_DAY));
both_sides!(sand_overwrites_faster_rain, replace(RAIN_DANCE, SANDSTORM));
both_sides!(sun_overwrites_faster_sand, replace(SANDSTORM, SUNNY_DAY));
both_sides!(rain_overwrites_faster_sand, replace(SANDSTORM, RAIN_DANCE));

gen3_only! {
    both_sides!(hail_overwrites_faster_sun, replace(SUNNY_DAY, HAIL));
    both_sides!(hail_overwrites_faster_rain, replace(RAIN_DANCE, HAIL));
    both_sides!(hail_overwrites_faster_sand, replace(SANDSTORM, HAIL));
    both_sides!(sun_overwrites_faster_hail, replace(HAIL, SUNNY_DAY));
    both_sides!(rain_overwrites_faster_hail, replace(HAIL, RAIN_DANCE));
    both_sides!(sand_overwrites_faster_hail, replace(HAIL, SANDSTORM));
}
