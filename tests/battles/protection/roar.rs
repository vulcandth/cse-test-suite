use super::*;

fn roar(side: Side, movement: Move, action: Move, expected: u8) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [action]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [movement]),
    )?;
    let t = play(&mut b, side, action, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).slot, expected);
    assert_eq!(
        t.after.active(side.other()).pp(movement) + 1,
        t.before.active(side.other()).pp(movement)
    );
    Ok(())
}
both_sides!(roar_against_protect, roar(ROAR, PROTECT, 1));
both_sides!(roar_against_detect, roar(ROAR, DETECT, 1));
both_sides!(roar_against_endure, roar(ROAR, ENDURE, 2));
both_sides!(roar_against_splash, roar(ROAR, SPLASH, 2));
both_sides!(roar_against_fly, roar(ROAR, FLY, 1));
both_sides!(roar_against_dig, roar(ROAR, DIG, 1));
both_sides!(whirlwind_against_protect, roar(WHIRLWIND, PROTECT, 1));
both_sides!(whirlwind_against_detect, roar(WHIRLWIND, DETECT, 1));
both_sides!(whirlwind_against_endure, roar(WHIRLWIND, ENDURE, 2));
both_sides!(whirlwind_against_splash, roar(WHIRLWIND, SPLASH, 2));
// Whirlwind against Fly and Dig is covered in accuracy/hidden.rs.
