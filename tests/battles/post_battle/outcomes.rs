use super::*;

// A known successful conversion roll distinguishes an actual victory
// from a turn that merely ends a wild encounter.
fn finish(action: Action, enemy: Move, expected: Outcome, wild: bool) -> Result<()> {
    let player = mon(MEW, [DRAGON_RAGE, TELEPORT, ROAR, SPLASH]).hp(1);
    let reserve = mon(SHUCKLE, [SPLASH]).hp(0).item(item::BERRY);
    let foe = mon(MAGIKARP, [SPLASH, TELEPORT, DRAGON_RAGE])
        .level(5)
        .hp(1);
    let builder = Battle::builder([player, reserve], foe).visited_goldenrod();
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    let t = b.turn(action, enemy)?;
    assert_eq!(t.after.outcome, expected);
    if expected == Outcome::Won {
        b.after_roll(0, 255);
    }
    let end = b.finish()?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 0);
    assert_eq!(b.emulator().byte("wBattleType")?, 0);
    assert_eq!(end.rolls.is_empty(), expected != Outcome::Won);
    assert_eq!(
        b.party(Player, 2)?.item,
        if expected == Outcome::Won {
            item::BERRY_JUICE
        } else {
            item::BERRY
        }
    );
    Ok(())
}

#[test]
fn trainer_victory() -> Result<()> {
    finish(DRAGON_RAGE.into(), SPLASH, Outcome::Won, false)
}

#[test]
fn wild_victory() -> Result<()> {
    finish(DRAGON_RAGE.into(), SPLASH, Outcome::Won, true)
}

#[test]
fn trainer_loss() -> Result<()> {
    finish(SPLASH.into(), DRAGON_RAGE, Outcome::Lost, false)
}

#[test]
fn wild_loss() -> Result<()> {
    finish(SPLASH.into(), DRAGON_RAGE, Outcome::Lost, true)
}

#[test]
fn escape() -> Result<()> {
    finish(Run, SPLASH, Outcome::Escaped, true)
}

#[test]
fn teleport() -> Result<()> {
    finish(TELEPORT.into(), SPLASH, Outcome::Escaped, true)
}

#[test]
fn enemy_teleport() -> Result<()> {
    finish(SPLASH.into(), TELEPORT, Outcome::Fled, true)
}

#[test]
fn roar() -> Result<()> {
    finish(ROAR.into(), SPLASH, Outcome::Fled, true)
}
