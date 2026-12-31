//! Compare the received party with the active lead after the real DoBattle.
//! Check the record boundaries before interpreting the status byte.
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
both_sides!(remote_lead_from_received_party, lead(Opponent));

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

// Keep the real party exchange, both send-outs and the first attack together.
// The caught locations differ from the levels. Seismic Toss uses the attacker's
// level and must give the same knockout boundary on both consoles.
fn opening_hit(side: Side, hp: u16) -> Result<()> {
    let attacker = mon(MEW, [SEISMIC_TOSS])
        .level(43)
        .caught_location(13)
        .hp(61);
    let target = mon(EEVEE, [SPLASH]).level(37).caught_location(19).hp(hp);
    let club = match side {
        Player => pair(attacker, target)?,
        Opponent => pair(target, attacker)?,
    };
    let mut club = exchange(club, Colosseum)?;
    let original = club.party(side, Player, 1)?;
    let victim = club.party(side.other(), Player, 1)?;
    club.send_out()?;
    let mut b = club.into_battle()?;
    let turn = play(&mut b, side, SEISMIC_TOSS, SPLASH)?;
    synced(&turn);
    let a = turn.view(side);
    let b_view = turn.view(side.other());
    assert_eq!(a.before.opponent.member, victim);
    assert_eq!(b_view.before.opponent.member, original);
    for view in [a, b_view] {
        assert_eq!(view.hits.len(), 1);
        assert_eq!(view.hits[0].damage(), 43);
    }
    assert_eq!(a.after.opponent.hp, hp - 43);
    if hp == 44 {
        assert_eq!(a.after.outcome, Outcome::InProgress);
        assert_eq!(b_view.after.outcome, Outcome::InProgress);
        assert_eq!(
            a.messages.moves(),
            [(Player, SEISMIC_TOSS), (Opponent, SPLASH)]
        );
        let next = play(&mut b, side, SEISMIC_TOSS, SPLASH)?;
        synced(&next);
        assert_eq!(next.view(side).before, a.after);
        assert_eq!(next.view(side).after.outcome, Outcome::Won);
        assert_eq!(next.view(side.other()).after.outcome, Outcome::Lost);
    } else {
        assert_eq!(a.messages.moves(), [(Player, SEISMIC_TOSS)]);
        assert_eq!(a.after.outcome, Outcome::Won);
        assert_eq!(b_view.after.outcome, Outcome::Lost);
    }
    results::finish(&mut b, side, results::WIN, results::LOSS)?;
    assert_eq!(b.party(side, Player, 1)?, original);
    assert_eq!(b.party(side.other(), Player, 1)?, victim);
    Ok(())
}
both_sides!(the_first_attack_removes_the_last_43_hp, opening_hit(43));
both_sides!(
    one_extra_hp_allows_a_reply_and_another_turn,
    opening_hit(44)
);
