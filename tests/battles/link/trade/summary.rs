use super::*;

fn read(side: Side, team: Side, slot: u8, key: Browse, expected: u8) -> Result<()> {
    let large = [
        mon(RAICHU, [SURF]),
        mon(EEVEE, [TACKLE]),
        egg(PICHU, [THUNDERSHOCK]),
    ];
    let mut t = begin(
        if team == Player { side } else { side.other() },
        large,
        mon(MEW, [SPLASH]),
    )?;
    let s = t.summary(side, team, slot, key)?;
    assert_eq!(s.slot, expected);
    assert_eq!(s.member, t.party(side, team, expected)?);
    assert_eq!(s.member.is_egg, expected == 3);
    mirrored(&t)
}
both_sides!(
    local_summary_uses_the_selected_reserve,
    read(Player, 2, Browse::Open, 2)
);
both_sides!(
    partner_summary_uses_the_selected_reserve,
    read(Opponent, 2, Browse::Open, 2)
);
both_sides!(
    partner_egg_opens_beyond_the_local_party,
    read(Opponent, 3, Browse::Open, 3)
);
both_sides!(
    up_returns_from_the_egg_to_the_previous_partner,
    read(Opponent, 3, Browse::Up, 2)
);
both_sides!(up_stops_at_the_first_slot, read(Opponent, 1, Browse::Up, 1));
both_sides!(
    down_uses_the_longer_partner_party,
    read(Opponent, 1, Browse::Down, 2)
);
both_sides!(
    down_can_reach_the_last_egg,
    read(Player, 2, Browse::Down, 3)
);
both_sides!(
    down_stops_at_a_partner_egg_in_the_last_slot,
    read(Opponent, 3, Browse::Down, 3)
);

fn short(side: Side, team: Side, count: u8, expected: u8) -> Result<()> {
    let party = [mon(EEVEE, [TACKLE]), mon(RAICHU, [SURF])];
    let other = [mon(ONIX, [SCREECH]), mon(ABRA, [TELEPORT])];
    let mut t = begin(
        side,
        party[..count as usize].to_vec(),
        other[..if team == Opponent { 1 } else { 2 }].to_vec(),
    )?;
    let s = t.summary(side, team, 1, Browse::Down)?;
    assert_eq!(s.slot, expected);
    assert_eq!(s.member, t.party(side, team, expected)?);
    Ok(())
}
both_sides!(
    down_stops_at_the_shorter_partner_count,
    short(Opponent, 2, 1)
);
both_sides!(down_stops_at_the_shorter_local_count, short(Player, 1, 1));
both_sides!(down_advances_with_equal_counts, short(Player, 2, 2));

fn repeat(side: Side) -> Result<()> {
    let mut t = begin(
        side,
        [mon(RAICHU, [THUNDER]), mon(PIKACHU, [GROWL])],
        [mon(EEVEE, [TACKLE]), mon(ONIX, [SCREECH])],
    )?;
    assert_eq!(
        t.summary(side, Opponent, 1, Browse::Open)?.member.species,
        EEVEE
    );
    assert_eq!(
        t.summary(side, Opponent, 1, Browse::Down)?.member.species,
        ONIX
    );
    assert_eq!(t.summary(side, Opponent, 2, Browse::Down)?.slot, 2);
    let r = choose(&mut t, side, Offer(2, Accept), Offer(1, Accept))?;
    confirmed(&r, side, 2, 1, 0);
    prompt(&r, side, "PIKACHU", "EEVEE");
    mirrored(&t)
}
both_sides!(an_offer_after_two_summaries_uses_the_new_slot, repeat());
