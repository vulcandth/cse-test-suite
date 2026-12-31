//! The recipient evolves the new last party member after a trade.
use super::*;
use item::{DRAGON_SCALE, EVERSTONE, KINGS_ROCK, METAL_COAT, NO_ITEM, UP_GRADE};

fn receive(
    side: Side,
    species: Species,
    held: Item,
    result: Species,
    remaining: Item,
) -> Result<()> {
    let a = mon(species, [TACKLE]).level(40).item(held).ot_id(0x1234);
    let mut t = begin(side, a, mon(EEVEE, [GROWL]))?;
    let r = t.trade(1, 1)?;
    confirmed(&r, side, 1, 1, 0);
    let receiver = side.other();
    let new = t.party(receiver, Player, 1)?;
    assert_eq!(new.species, result);
    assert_eq!(new.item, remaining);
    assert_eq!(new.level, 40);
    assert_eq!(new.hp, new.max_hp);
    assert_eq!(new.moves[0], TACKLE);
    assert_eq!(t.emulator(receiver).word("wPartyMon1ID")?, 0x1234);
    assert!(t.emulator(receiver).caught(species)?);
    assert!(t.emulator(receiver).caught(result)?);
    mirrored(&t)
}

macro_rules! direct {
    ($($name:ident: $before:ident => $after:ident),+ $(,)?) => {$(
        mod $name {
            use super::*;
            both_sides!(evolves_without_a_held_item, receive($before, NO_ITEM, $after, NO_ITEM));
            both_sides!(everstone_prevents_evolution, receive($before, EVERSTONE, $before, EVERSTONE));
        }
    )+}
}

direct! {
    kadabra: KADABRA => ALAKAZAM,
    machoke: MACHOKE => MACHAMP,
    graveler: GRAVELER => GOLEM,
    haunter: HAUNTER => GENGAR,
}

macro_rules! held {
    ($($name:ident: $before:ident, $item:ident => $after:ident),+ $(,)?) => {$(
        mod $name {
            use super::*;
            both_sides!(evolution_consumes_the_item, receive($before, $item, $after, NO_ITEM));
            both_sides!(no_evolution_without_the_item, receive($before, NO_ITEM, $before, NO_ITEM));
        }
    )+}
}

held! {
    onix: ONIX, METAL_COAT => STEELIX,
    scyther: SCYTHER, METAL_COAT => SCIZOR,
    porygon: PORYGON, UP_GRADE => PORYGON2,
    seadra: SEADRA, DRAGON_SCALE => KINGDRA,
    slowpoke: SLOWPOKE, KINGS_ROCK => SLOWKING,
    poliwhirl: POLIWHIRL, KINGS_ROCK => POLITOED,
}

both_sides!(
    a_direct_evolution_keeps_an_unrelated_item,
    receive(MACHOKE, METAL_COAT, MACHAMP, METAL_COAT)
);
both_sides!(
    the_wrong_item_stays_on_onix,
    receive(ONIX, DRAGON_SCALE, ONIX, DRAGON_SCALE)
);

fn onix(side: Side, cancel: bool) -> Result<()> {
    let mut t = begin(
        side,
        mon(ONIX, [TACKLE]).item(if cancel { METAL_COAT } else { NO_ITEM }),
        mon(EEVEE, [TACKLE]).item(if cancel { NO_ITEM } else { METAL_COAT }),
    )?;
    let r = choose(
        &mut t,
        side,
        Offer(1, if cancel { Cancel } else { Accept }),
        Offer(1, Accept),
    )?;
    assert_eq!(r.completed, !cancel);
    let here = t.party(side, Player, 1)?;
    let there = t.party(side.other(), Player, 1)?;
    assert_eq!(here.item, METAL_COAT);
    assert_eq!(there.item, NO_ITEM);
    let expected = if cancel { (ONIX, EEVEE) } else { (EEVEE, ONIX) };
    assert_eq!((here.species, there.species), expected);
    mirrored(&t)
}
both_sides!(
    a_metal_coat_on_the_other_offer_cannot_evolve_onix,
    onix(false)
);
both_sides!(
    a_cancellation_preserves_both_species_and_the_coat,
    onix(true)
);

fn both(side: Side) -> Result<()> {
    let mut t = begin(
        side,
        [
            mon(ONIX, [TACKLE]).item(METAL_COAT),
            mon(GRAVELER, [ROCK_THROW]),
        ],
        [mon(KADABRA, [CONFUSION]), mon(HAUNTER, [LICK])],
    )?;
    confirmed(&t.trade(1, 1)?, side, 1, 1, 0);
    assert_eq!(t.party(side, Player, 1)?.species, GRAVELER);
    assert_eq!(t.party(side, Player, 2)?.species, ALAKAZAM);
    assert_eq!(t.party(side.other(), Player, 1)?.species, HAUNTER);
    assert_eq!(t.party(side.other(), Player, 2)?.species, STEELIX);
    assert_eq!(t.party(side.other(), Player, 2)?.item, NO_ITEM);
    mirrored(&t)
}
both_sides!(only_the_received_members_evolve_on_each_console, both());
