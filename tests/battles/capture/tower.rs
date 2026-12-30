//! Compare normal trainers, the Tower and both Colosseum clock roles.
//! Link entry starts with both rosters already exchanged.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Venue {
    Trainer,
    Tower,
    LinkExternal,
    LinkInternal,
}
use Venue::*;

fn team(
    venue: Venue,
    lead: Species,
    reserve: Species,
    prior: bool,
) -> Result<cse_test_suite::Emulator> {
    let setup = Battle::builder(
        [
            mon(SNORLAX, [DRAGON_RAGE, SPLASH]),
            mon(PIKACHU, [SPLASH]),
            mon(LAPRAS, [SPLASH]),
        ],
        [
            mon(lead, [SPLASH]).hp(30),
            mon(reserve, [SPLASH]),
            mon(MARILL, [SPLASH]),
        ],
    )
    .pokedex();
    let setup = if prior {
        setup.registered([lead, reserve])
    } else {
        setup
    };
    match venue {
        Trainer => setup.roster(),
        Tower => setup.tower().roster(),
        LinkExternal | LinkInternal => {
            let mut b = setup.roster()?;
            b.set("wLinkMode", 3)?;
            b.set(
                "hSerialConnectionStatus",
                if venue == LinkExternal { 1 } else { 2 },
            )?;
            Ok(b)
        }
    }
}
fn entry(venue: Venue, foe: Species, method: Entry, prior: bool) -> Result<()> {
    let (lead, reserve) = if method == Entry::Lead {
        (foe, VULPIX)
    } else {
        (VULPIX, foe)
    };
    let mut b = team(venue, lead, reserve, prior)?;
    b.send_out(Entry::Lead)?;
    if method != Entry::Lead {
        assert_eq!(b.seen(foe)?, prior);
        b.send_out(method)?;
    }
    assert_eq!(b.species_at("wEnemyMonSpecies")?, foe);
    assert!(!b.seen(MARILL)?);
    assert_eq!(b.caught(foe)?, prior);
    assert_eq!(b.seen(foe)?, prior || venue == Trainer);
    Ok(())
}
#[test]
fn trainer_lead_unseen() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Lead, false)
}

#[test]
fn trainer_switch_unseen() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Switch(2), false)
}

#[test]
fn trainer_replacement_unseen() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Replacement(2), false)
}

#[test]
fn trainer_lead_owned() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Lead, true)
}

#[test]
fn trainer_switch_owned() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Switch(2), true)
}

#[test]
fn trainer_replacement_owned() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Replacement(2), true)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn tower_lead_unseen() -> Result<()> {
    entry(Tower, EEVEE, Entry::Lead, false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn tower_switch_unseen() -> Result<()> {
    entry(Tower, EEVEE, Entry::Switch(2), false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn tower_replacement_unseen() -> Result<()> {
    entry(Tower, EEVEE, Entry::Replacement(2), false)
}

#[test]
fn tower_lead_owned() -> Result<()> {
    entry(Tower, EEVEE, Entry::Lead, true)
}

#[test]
fn tower_switch_owned() -> Result<()> {
    entry(Tower, EEVEE, Entry::Switch(2), true)
}

#[test]
fn tower_replacement_owned() -> Result<()> {
    entry(Tower, EEVEE, Entry::Replacement(2), true)
}
#[test]
fn trainer_forced_unseen() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Forced(2), false)
}

#[test]
fn trainer_forced_owned() -> Result<()> {
    entry(Trainer, EEVEE, Entry::Forced(2), true)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn tower_forced_unseen() -> Result<()> {
    entry(Tower, EEVEE, Entry::Forced(2), false)
}

#[test]
fn tower_forced_owned() -> Result<()> {
    entry(Tower, EEVEE, Entry::Forced(2), true)
}
#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_external_lead_unseen() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Lead, false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_external_switch_unseen() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Switch(2), false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_external_replacement_unseen() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Replacement(2), false)
}

#[test]
fn link_external_lead_owned() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Lead, true)
}

#[test]
fn link_external_switch_owned() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Switch(2), true)
}

#[test]
fn link_external_replacement_owned() -> Result<()> {
    entry(LinkExternal, EEVEE, Entry::Replacement(2), true)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_internal_lead_unseen() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Lead, false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_internal_switch_unseen() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Switch(2), false)
}

#[test]
#[ignore = "Tower and Colosseum opponents set the seen flag during send-out. See docs/regressions.md."]
fn link_internal_replacement_unseen() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Replacement(2), false)
}

#[test]
fn link_internal_lead_owned() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Lead, true)
}

#[test]
fn link_internal_switch_owned() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Switch(2), true)
}

#[test]
fn link_internal_replacement_owned() -> Result<()> {
    entry(LinkInternal, EEVEE, Entry::Replacement(2), true)
}
