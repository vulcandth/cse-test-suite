//! Both branches defer evolution until battle exit. Use the KO to
//! earn the level and let the game decide which party slots are eligible.
use crate::support::prelude::*;

mod cancellation;
mod dex;
mod everstone;
mod friendship;
mod held;
mod level;
mod messages;
mod party;
mod tyrogue;
gen3_only! {
    mod shedinja;
    mod wurmple;
}

fn target() -> Mon {
    mon(MAGIKARP, [SPLASH]).level(5).hp(1)
}
fn candidate(species: Species, level: u8) -> Mon {
    mon(species, [DRAGON_RAGE]).level(level - 1).xp_to_next(1)
}
fn knockout(b: &mut Battle) -> Result<Turn> {
    b.turn(DRAGON_RAGE, SPLASH)
}

fn check(b: &Battle, slot: u8, species: Species) -> Result<()> {
    assert_eq!(b.party(Player, slot)?.species, species);
    let id = b.emulator().byte(&format!("wPartyMon{slot}Species"))?;
    let ids = b.emulator().read::<7>("wPartySpecies")?;
    assert_eq!(
        ids[usize::from(slot - 1)],
        if b.party(Player, slot)?.is_egg {
            0xfd
        } else {
            id
        },
        "party list and party record differ"
    );
    let count = usize::from(b.emulator().byte("wPartyCount")?);
    assert_eq!(ids[count], 255, "missing end of party marker");
    Ok(())
}

fn gain(member: Mon, time: TimeOfDay) -> Result<Battle> {
    let mut b = Battle::builder(member, target())
        .time_of_day(time)
        .start()?;
    // Wynaut gets four offers at 15. The initial attack occupies one slot.
    if b.player().species == WYNAUT && b.player().level == 14 {
        b.decline_move(SAFEGUARD);
    }
    let t = knockout(&mut b)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert_eq!(b.party(Player, 1)?.level, t.before.player.level + 1);
    check(&b, 1, t.before.player.species)?;
    t.messages.assert_absent("EvolvingText");
    Ok(b)
}

fn level_up(member: Mon, time: TimeOfDay, expected: Species) -> Result<()> {
    let mut b = gain(member, time)?;
    let before = b.party(Player, 1)?;
    let end = b.finish()?;
    check(&b, 1, expected)?;
    let after = b.party(Player, 1)?;
    assert_eq!(after.item, before.item);
    assert_eq!(after.level, before.level);
    assert_eq!(end.attempts.len(), usize::from(expected != before.species));
    if let Some(attempt) = end.attempts.first() {
        assert_eq!(
            (attempt.slot, attempt.from, attempt.to),
            (1, before.species, expected)
        );
    }
    Ok(())
}
