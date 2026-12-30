use crate::support::{
    items::inflict,
    prelude::*,
    sides::{both_sides, held},
};

const SUPPLY: Item = item::PSNCUREBERRY;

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

both_sides!(cures_poison, cure(POISONPOWDER));
both_sides!(cures_bad_poison, cure(TOXIC));
both_sides!(
    healthy_holder_keeps_the_berry,
    keep(SPLASH, Status::Healthy)
);
both_sides!(no_cure_for_paralysis, keep(THUNDER_WAVE, Status::Paralysis));
