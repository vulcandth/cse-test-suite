use super::*;

fn cancel(side: Side, decision: TradeDecision) -> Result<()> {
    let mut t = trade_pair()?;
    let before = [t.party(Player, Player, 1)?, t.party(Opponent, Player, 1)?];
    let r = choose(&mut t, side, Offer(1, decision), Offer(1, Accept))?;
    assert!(!r.completed && !r.closed);
    wire(&r, side, &[(0, 0), (1, 2)]);
    for s in [Player, Opponent] {
        assert_eq!(r.view(s).messages, [PROMPT, CANCELED]);
        assert_eq!(t.party(s, Player, 1)?, before[s as usize]);
    }
    mirrored(&t)
}
both_sides!(the_cancel_row_stops_the_trade, cancel(Cancel));
both_sides!(the_b_button_stops_the_trade, cancel(Back));

#[test]
fn two_cancellations_return_to_selection() -> Result<()> {
    let mut t = trade_pair()?;
    let r = t.offer(Offer(1, Cancel), Offer(1, Back))?;
    wire(&r, Player, &[(0, 0), (1, 1)]);
    assert!(!r.completed && !r.closed);
    assert_eq!(t.party(Player, Player, 1)?.species, EEVEE);
    assert_eq!(t.party(Opponent, Player, 1)?.species, PIKACHU);
    mirrored(&t)
}

#[test]
fn two_acceptances_exchange_members_and_announce_completion() -> Result<()> {
    let mut t = trade_pair()?;
    let r = t.trade(1, 1)?;
    confirmed(&r, Player, 1, 1, 0);
    assert_eq!(t.party(Player, Player, 1)?.species, PIKACHU);
    assert_eq!(t.party(Opponent, Player, 1)?.species, EEVEE);
    assert!(r.bytes.contains(&LinkByte {
        player: 0x72,
        opponent: Some(0x72)
    }));
    mirrored(&t)
}

#[test]
fn the_confirmation_prompt_names_the_local_species_first() -> Result<()> {
    let r = trade_pair()?.trade(1, 1)?;
    prompt(&r, Player, "EEVEE", "PIKACHU");
    prompt(&r, Opponent, "PIKACHU", "EEVEE");
    Ok(())
}

#[test]
fn nicknames_do_not_replace_species_in_the_offer() -> Result<()> {
    let mut a = console(Player, mon(EEVEE, [TACKLE]))?;
    let mut b = console(Opponent, mon(PIKACHU, [THUNDERBOLT]))?;
    a.write("wPartyMon1Nickname", &name("ALPHA"))?;
    b.write("wPartyMon1Nickname", &name("BETA"))?;
    let mut t = CableClub::new(a, b)?.trade_center()?;
    let r = t.trade(1, 1)?;
    prompt(&r, Player, "EEVEE", "PIKACHU");
    prompt(&r, Opponent, "PIKACHU", "EEVEE");
    assert_eq!(t.emulator(Player).read("wPartyMon1Nickname")?, name("BETA"));
    assert_eq!(
        t.emulator(Opponent).read("wPartyMon1Nickname")?,
        name("ALPHA")
    );
    Ok(())
}

#[test]
fn withdrawal_before_selecting_trade_sends_no_slot() -> Result<()> {
    let mut t = trade_pair()?;
    let r = t.offer(Withdraw(1), Withdraw(1))?;
    wire(&r, Player, &[]);
    assert!(!r.completed && !r.closed);
    for s in [Player, Opponent] {
        assert!(r.view(s).messages.is_empty());
        assert!(r.view(s).prompt.is_none());
    }
    assert_eq!(t.party(Player, Player, 1)?.species, EEVEE);
    mirrored(&t)
}

#[test]
fn both_exit_requests_close_the_session() -> Result<()> {
    let mut t = trade_pair()?;
    let r = t.finish()?;
    wire(&r, Player, &[(15, 15)]);
    assert!(!r.completed && r.closed);
    assert!(t.trade(1, 1).is_err());
    assert!(t.finish().is_err());
    Ok(())
}
