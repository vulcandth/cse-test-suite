use super::*;

fn again(side: Side, action: TradeChoice, reply: TradeChoice) -> Result<()> {
    let mut t = begin(
        side,
        [mon(RAICHU, [THUNDER]), mon(EEVEE, [TACKLE])],
        mon(PIKACHU, [GROWL]),
    )?;
    let first = choose(&mut t, side, action, reply)?;
    assert!(!first.completed && !first.closed);
    if action == Exit {
        wire(&first, side, &[(15, 0)]);
        assert!(first.view(side.other()).prompt.is_none());
    }
    let second = choose(&mut t, side, Offer(2, Accept), Offer(1, Accept))?;
    confirmed(&second, side, 2, 1, 0);
    prompt(&second, side, "EEVEE", "PIKACHU");
    assert_eq!(t.party(side, Player, 1)?.species, RAICHU);
    assert_eq!(t.party(side, Player, 2)?.species, PIKACHU);
    assert_eq!(t.party(side.other(), Player, 1)?.species, EEVEE);
    mirrored(&t)
}
both_sides!(
    a_new_selection_can_follow_a_withdrawal,
    again(Withdraw(1), Withdraw(1))
);
both_sides!(
    a_new_selection_replaces_a_canceled_offer,
    again(Offer(1, Cancel), Offer(1, Accept))
);
both_sides!(
    one_exit_request_does_not_prevent_another_trade,
    again(Exit, Offer(1, Accept))
);

#[test]
fn a_second_trade_can_return_both_original_members() -> Result<()> {
    let mut t = trade_pair()?;
    let original = [t.party(Player, Player, 1)?, t.party(Opponent, Player, 1)?];
    confirmed(&t.trade(1, 1)?, Player, 1, 1, 0);
    assert_eq!(t.party(Player, Player, 1)?, original[1]);
    confirmed(&t.trade(1, 1)?, Player, 1, 1, 0);
    assert_eq!(t.party(Player, Player, 1)?, original[0]);
    assert_eq!(t.party(Opponent, Player, 1)?, original[1]);
    mirrored(&t)
}

fn verify(side: Side, a: Species, b: Species, code: u8) -> Result<()> {
    let mut t = begin(side, mon(a, [TACKLE]), mon(b, [GROWL]))?;
    let r = t.trade(1, 1)?;
    confirmed(&r, side, 1, 1, code);
    assert_eq!(t.party(side, Player, 1)?.species, b);
    assert_eq!(t.party(side.other(), Player, 1)?.species, a);
    mirrored(&t)
}
both_sides!(mew_sends_one, verify(MEW, EEVEE, 1));
both_sides!(celebi_sends_two, verify(CELEBI, EEVEE, 2));
both_sides!(mew_takes_priority_over_celebi, verify(MEW, CELEBI, 1));
both_sides!(mewtwo_sends_zero, verify(MEWTWO, EEVEE, 0));

#[test]
fn the_next_offer_shows_the_evolved_species() -> Result<()> {
    let mut t = begin(Player, mon(KADABRA, [CONFUSION]), mon(EEVEE, [TACKLE]))?;
    confirmed(&t.trade(1, 1)?, Player, 1, 1, 0);
    let r = t.offer(Offer(1, Cancel), Offer(1, Accept))?;
    prompt(&r, Player, "EEVEE", "ALAKAZAM");
    prompt(&r, Opponent, "ALAKAZAM", "EEVEE");
    assert_eq!(t.party(Opponent, Player, 1)?.species, ALAKAZAM);
    mirrored(&t)
}
