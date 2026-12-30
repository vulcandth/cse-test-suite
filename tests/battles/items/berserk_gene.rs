use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn opening(side: Side, roll: u8, duration: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH]).item(item::BERSERK_GENE),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_for("HandleBerserkGene.set_confuse_count", roll);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.stage(Attack), 2);
    assert_eq!(active.confusion_turns, duration - 1);
    held(&b, side, item::NO_ITEM)
}

both_sides!(minimum_duration, opening(0, 2));
both_sides!(maximum_duration, opening(3, 5));

fn cure(choice: Action, confused: bool) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [SPLASH]).item(item::BERSERK_GENE),
        mon(SNORLAX, [SPLASH]),
    )
    .bag([(item::FULL_HEAL, 1)])
    .start()?;
    b.roll_for("HandleBerserkGene.set_confuse_count", 3);
    let t = b.turn(choice, SPLASH)?;
    assert_eq!(t.after.player.stage(Attack), 2);
    assert_eq!(t.after.player.confused(), confused);
    assert_eq!(b.quantity(item::FULL_HEAL)?, u16::from(confused));
    held(&b, Player, item::NO_ITEM)
}

#[test]
fn full_heal_cures_berserk_gene_confusion() -> Result<()> {
    cure(use_item(item::FULL_HEAL).into(), false)
}

#[test]
fn splash_leaves_berserk_gene_confusion() -> Result<()> {
    cure(SPLASH.into(), true)
}

fn no_gene(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let user = t.after.active(side);
    assert!(!user.confused());
    assert_eq!(user.stage(Attack), 0);
    Ok(())
}
both_sides!(no_confusion_or_boost_without_the_item, no_gene());
