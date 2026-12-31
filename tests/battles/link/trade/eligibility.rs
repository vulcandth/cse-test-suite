//! After the selected member leaves, at least one battler must remain.
use super::*;

#[derive(Clone, Copy)]
enum Condition {
    Absent,
    Fainted,
    OneHp,
    Egg,
}

fn member(c: Condition) -> Mon {
    let m = mon(PIKACHU, [THUNDERSHOCK]);
    match c {
        Condition::Egg => egg(PICHU, [THUNDERSHOCK]).happiness(12),
        Condition::Fainted => m.hp(0),
        Condition::OneHp => m.hp(1),
        Condition::Absent => unreachable!(),
    }
}

fn fit(side: Side, reserve: Condition, incoming: Condition, allowed: bool) -> Result<()> {
    let mut local = vec![mon(EEVEE, [TACKLE])];
    if !matches!(reserve, Condition::Absent) {
        local.push(member(reserve));
    }
    let partner = [mon(SNORLAX, [REST]), member(incoming)];
    let mut t = begin(side, local, partner)?;
    let before = t.party(side, Player, 1)?;
    let candidate = t.party(side, Opponent, 2)?;
    let r = choose(&mut t, side, Offer(1, Accept), Offer(2, Accept))?;
    assert_eq!(r.completed, allowed);
    if allowed {
        confirmed(&r, side, 1, 2, 0);
        let n = t.count(side, Player)?;
        assert_eq!(t.party(side, Player, n)?, candidate);
        assert_eq!(t.party(side.other(), Player, 2)?, before);
    } else {
        wire(&r, side, &[(0, 1), (1, 2)]);
        assert_eq!(r.view(side).messages, [REFUSED, CANCELED]);
        assert_eq!(r.view(side.other()).messages, [PROMPT, CANCELED]);
        assert_eq!(t.party(side, Player, 1)?, before);
        assert_eq!(t.party(side.other(), Player, 2)?, candidate);
    }
    mirrored(&t)
}
use Condition::*;
both_sides!(
    cannot_trade_the_last_fit_member_for_a_fainted_one,
    fit(Absent, Fainted, false)
);
both_sides!(
    cannot_trade_the_last_fit_member_for_an_egg,
    fit(Absent, Egg, false)
);
both_sides!(
    one_hp_on_the_incoming_member_is_sufficient,
    fit(Absent, OneHp, true)
);
both_sides!(
    a_fainted_reserve_cannot_battle,
    fit(Fainted, Fainted, false)
);
both_sides!(an_egg_in_reserve_cannot_battle, fit(Egg, Fainted, false));
both_sides!(
    a_reserve_with_one_hp_allows_a_fainted_member,
    fit(OneHp, Fainted, true)
);
both_sides!(a_reserve_with_one_hp_allows_an_egg, fit(OneHp, Egg, true));

fn last(side: Side, fit: bool) -> Result<()> {
    let mut local = vec![mon(RAICHU, [TACKLE])];
    local.extend(vec![member(Fainted); 4]);
    local.push(member(if fit { OneHp } else { Fainted }));
    let mut t = begin(side, local, [mon(EEVEE, [TACKLE]), member(Fainted)])?;
    let r = choose(&mut t, side, Offer(1, Accept), Offer(2, Accept))?;
    assert_eq!(r.completed, fit);
    if fit {
        assert_eq!(t.party(side, Player, 5)?.hp, 1);
        assert_eq!(t.party(side, Player, 6)?.hp, 0);
    } else {
        assert_eq!(r.view(side).messages, [REFUSED, CANCELED]);
    }
    mirrored(&t)
}
both_sides!(the_last_fit_member_can_be_in_slot_six, last(true));
both_sides!(a_fainted_sixth_slot_cannot_approve_the_trade, last(false));

fn retry(side: Side) -> Result<()> {
    let mut t = begin(
        side,
        mon(EEVEE, [TACKLE]),
        [mon(SNORLAX, [REST]), member(Fainted)],
    )?;
    let r = choose(&mut t, side, Offer(1, Accept), Offer(2, Accept))?;
    assert_eq!(r.view(side).messages, [REFUSED, CANCELED]);
    confirmed(&t.trade(1, 1)?, side, 1, 1, 0);
    assert_eq!(t.party(side, Player, 1)?.species, SNORLAX);
    mirrored(&t)
}
both_sides!(a_refusal_can_be_followed_by_a_valid_offer, retry());

// The normal fixture rejects levels above 100. Change only the encoded
// level in the sending roster to exercise the receiving game's check.
fn level(side: Side, level: u8, accepted: bool) -> Result<()> {
    let mut sender = console(side, mon(EEVEE, [TACKLE]).level(100))?;
    sender.set("wPartyMon1Level", level)?;
    let partner = console(side.other(), mon(RAICHU, [THUNDER]))?;
    let mut t = if side == Player {
        CableClub::new(sender, partner)?
    } else {
        CableClub::new(partner, sender)?
    }
    .trade_center()?;
    assert_eq!(t.party(side.other(), Opponent, 1)?.level, level);
    let r = t.trade(1, 1)?;
    assert_eq!(r.completed, accepted);
    if accepted {
        confirmed(&r, side, 1, 1, 0);
        assert_eq!(t.party(side.other(), Player, 1)?.level, 100);
    } else {
        wire(&r, side, &[(0, 0), (2, 1)]);
        assert_eq!(r.view(side.other()).messages, [INVALID, CANCELED]);
        assert_eq!(t.party(side, Player, 1)?.species, EEVEE);
    }
    mirrored(&t)
}
both_sides!(level_one_hundred_is_valid, level(100, true));
both_sides!(level_one_hundred_and_one_is_abnormal, level(101, false));
