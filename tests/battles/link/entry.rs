//! Compare the received party with the active lead after the real DoBattle.
//! Read bytes directly because the Gen3 status field can be invalid.
use super::*;

pub(super) fn stats(b: &Emulator, prefix: &str) -> Result<(u8, u8, u16, u16)> {
    Ok((
        b.byte(&format!("{prefix}Level"))?,
        b.byte(&format!("{prefix}Status"))?,
        b.word(&format!("{prefix}HP"))?,
        b.word(&format!("{prefix}MaxHP"))?,
    ))
}

fn lead(console: Side, team: Side) -> Result<()> {
    let mut club = exchange(
        pair(
            mon(PIKACHU, [THUNDER]).caught_location(12).hp(61),
            mon(EEVEE, [TACKLE]).caught_location(19).hp(72),
        )?,
        Colosseum,
    )?;
    let (source, active, owner) = match team {
        Player => ("wPartyMon1", "wBattleMon", console),
        Opponent => ("wOTPartyMon1", "wEnemyMon", console.other()),
    };
    let before = stats(club.emulator(console), source)?;
    assert_eq!(before, stats(club.emulator(owner), "wPartyMon1")?);
    let expected = club.party(owner, Player, 1)?;
    assert_eq!(club.party(console, team, 1)?, expected);
    club.send_out()?;
    let b = club.emulator(console);
    assert_eq!(b.species_at(&format!("{active}Species"))?, expected.species);
    assert_eq!(stats(b, active)?, before);
    if team == Opponent {
        let mut battle = club.into_battle()?;
        let reply = if console == Player { TACKLE } else { THUNDER };
        let turn = play(&mut battle, console, Run, reply)?;
        assert_eq!(turn.view(console).after.outcome, Outcome::Lost);
        assert_eq!(turn.view(console.other()).after.outcome, Outcome::Won);
        synced(&turn);
        results::finish(&mut battle, console, results::LOSS, results::WIN)?;
        assert_eq!(battle.party(owner, Player, 1)?, expected);
    }
    Ok(())
}

both_sides!(local_lead_from_party, lead(Player));
both_sides!(
    remote_lead_from_received_party,
    lead(Opponent),
    ignore_gen3 = "InitEnemyMon copies level and HP one byte early. See docs/regressions.md."
);

fn trainer_class(side: Side) -> Result<()> {
    let club = exchange(teams()?, Colosseum)?;
    let expected = if side == Player {
        trainer::LINK_KRIS
    } else {
        trainer::CAL
    };
    assert_eq!(
        club.emulator(side).byte("wOtherTrainerClass")?,
        expected.id()
    );
    Ok(())
}
both_sides!(remote_class_matches_the_other_player, trainer_class());
