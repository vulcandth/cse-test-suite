use crate::support::{
    items::inflict,
    prelude::*,
    sides::{both_sides, held},
};

const SUPPLY: Item = item::MIRACLEBERRY;

fn cure(side: Side, attack: Move) -> Result<()> {
    let b = inflict(side, SUPPLY, attack)?;
    let holder = b.state().active(side);
    assert_eq!(holder.status, Status::Healthy);
    assert!(!holder.confused());
    assert_eq!(b.party(side, 1)?.status, Status::Healthy);
    held(&b, side, item::NO_ITEM)
}

fn keep(side: Side, movement: Move, expected: Status) -> Result<()> {
    let b = inflict(side, SUPPLY, movement)?;
    assert_eq!(b.state().active(side).status, expected);
    held(&b, side, SUPPLY)
}

both_sides!(cures_paralysis, cure(THUNDER_WAVE));
both_sides!(cures_poison, cure(POISONPOWDER));
both_sides!(cures_bad_poison, cure(TOXIC));
both_sides!(cures_burn, cure(FIRE_PUNCH));
both_sides!(cures_freeze, cure(ICE_BEAM));
both_sides!(cures_sleep, cure(SING));
both_sides!(cures_confusion, cure(CONFUSE_RAY));
both_sides!(
    healthy_holder_keeps_the_berry,
    keep(SPLASH, Status::Healthy)
);
