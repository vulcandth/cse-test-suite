use super::*;

fn bag(attack: Move, reply: Move, prior: bool, heal: bool) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [attack]).hp(100), mon(LAPRAS, [reply, SPLASH]))
        .bag([(item::POTION, 1)])
        .start()?;
    if prior {
        let first = b.turn(attack, SPLASH)?;
        assert_eq!(first.hits.len(), 1);
    }
    if heal {
        let t = b.turn(use_item(item::POTION), reply)?;
        assert_eq!(b.quantity(item::POTION)?, 0);
        assert_eq!(t.after.player.hp, 120);
        assert_eq!(t.hits.len(), 0);
        assert_eq!(t.after.opponent.pp(reply) + 1, t.before.opponent.pp(reply));
    } else {
        let t = b.turn(attack, reply)?;
        response(&t, Opponent, attack, reply, true);
    }
    Ok(())
}
#[test]
fn counter_potion_on_entry() -> Result<()> {
    bag(TACKLE, COUNTER, false, true)
}

#[test]
fn counter_potion_after_a_hit() -> Result<()> {
    bag(TACKLE, COUNTER, true, true)
}

#[test]
fn counter_second_attack() -> Result<()> {
    bag(TACKLE, COUNTER, true, false)
}

#[test]
fn mirror_coat_potion_on_entry() -> Result<()> {
    bag(WATER_GUN, MIRROR_COAT, false, true)
}

#[test]
fn mirror_coat_potion_after_a_hit() -> Result<()> {
    bag(WATER_GUN, MIRROR_COAT, true, true)
}

#[test]
fn mirror_coat_second_attack() -> Result<()> {
    bag(WATER_GUN, MIRROR_COAT, true, false)
}
