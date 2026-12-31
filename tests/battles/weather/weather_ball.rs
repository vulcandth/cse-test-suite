use super::*;

fn strike(side:Side,setup:Move)->Result<Hit>{
 let mut b=battle(side,mon(MEW,[setup,WEATHER_BALL]),mon(MEW,[SPLASH]))?;
 play(&mut b,side,setup,SPLASH)?;
 let t=play(&mut b,side,WEATHER_BALL,SPLASH)?;
 assert_eq!(t.before.weather,condition(setup));
 let hit=*t.hits_by(side).next().unwrap();
 assert_eq!(hit.movement,WEATHER_BALL);
 assert!(!hit.critical);
 Ok(hit)
}
fn element(side:Side,setup:Move,kind:Type)->Result<()>{
 assert_eq!(strike(side,setup)?.move_type,kind);
 Ok(())
}
// With equal stats the level 50 base is 22. In Gen3 the bonus doubles
// damage after the weather modifier and the constant two HP.
fn damage(side:Side,setup:Move,expected:u16)->Result<()>{
 assert_eq!(strike(side,setup)?.damage(),expected);
 Ok(())
}
both_sides!(clear_type, element(SPLASH,types::NORMAL));
both_sides!(clear_damage, damage(SPLASH,24));
both_sides!(sun_type, element(SUNNY_DAY,types::FIRE));
both_sides!(sun_damage, damage(SUNNY_DAY,70));
both_sides!(rain_type, element(RAIN_DANCE,types::WATER));
both_sides!(rain_damage, damage(RAIN_DANCE,70));
both_sides!(sand_type, element(SANDSTORM,types::ROCK));
both_sides!(sand_damage, damage(SANDSTORM,48));
both_sides!(hail_type, element(HAIL,types::ICE));
both_sides!(hail_damage, damage(HAIL,48));
