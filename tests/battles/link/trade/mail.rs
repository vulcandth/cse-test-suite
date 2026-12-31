//! The held item and the stationery reattached from the mailbox
//! must identify the same item, even with unrelated conversion tables.
use super::*;
use crate::support::mail;

fn send(side: Side, held: Item, mail: Item) -> Result<(LinkTrade, [u8; 47])> {
    let mut a = console(side, mon(EEVEE, [TACKLE]).item(mail).ot_id(0x1234))?;
    let mut b = console(
        side.other(),
        [mon(PIKACHU, [GROWL]), mon(RAICHU, [THUNDER]).item(held)],
    )?;
    for emu in [&mut a, &mut b] {
        emu.call("DeletePartyMonMail")?;
    }
    let written = mail::write(&mut a)?;
    let mut t = if side == Player {
        CableClub::new(a, b)?
    } else {
        CableClub::new(b, a)?
    }
    .trade_center()?;
    let r = t.trade(1, 1)?;
    confirmed(&r, side, 1, 1, 0);
    let owner = side.other();
    assert_eq!(t.party(owner, Player, 1)?.item, held);
    assert_eq!(t.party(owner, Player, 2)?.item, mail);
    assert_eq!(t.party(owner, Player, 2)?.species, EEVEE);
    mirrored(&t)?;
    Ok((t, written))
}

fn attach(side: Side, held: Item, mail: Item) -> Result<()> {
    let (mut t, written) = send(side, held, mail)?;
    t.finish()?;
    let mut consoles = t.into_consoles();
    let b = &mut consoles[side.other() as usize];
    let received = b.read::<47>("sPartyMon2Mail")?;
    assert_eq!(&received[..45], &written[..45]);
    assert_eq!(b.read("sPartyMon2MailBackup")?, received);
    assert_eq!(b.party_member(Player, 2)?.item, mail);
    mail::deposit(b, 2)?;
    mail::attach(b, 2)?;
    assert_eq!(b.party_member(Player, 2)?.item, mail);
    Ok(())
}
both_sides!(
    eon_mail_reattaches_with_an_empty_reserve_slot,
    attach(item::NO_ITEM, item::EON_MAIL)
);
both_sides!(
    eon_mail_reattaches_with_a_berry_on_the_reserve,
    attach(item::BERRY, item::EON_MAIL),
    ignore_both = "The receiver keeps the sender’s temporary Mail IDs. See docs/regressions.md."
);
both_sides!(
    flower_mail_reattaches_with_an_empty_reserve_slot,
    attach(item::NO_ITEM, item::FLOWER_MAIL)
);
both_sides!(
    flower_mail_reattaches_with_a_berry_on_the_reserve,
    attach(item::BERRY, item::FLOWER_MAIL),
    ignore_both = "The receiver keeps the sender’s temporary Mail IDs. See docs/regressions.md."
);

fn design(side: Side, held: Item) -> Result<()> {
    let (mut t, _) = send(side, held, item::EON_MAIL)?;
    t.finish()?;
    let mut consoles = t.into_consoles();
    let b = &mut consoles[side.other() as usize];
    assert_eq!(b.mail_design(2)?, "LoadEonMailGFX");
    Ok(())
}
both_sides!(
    eon_design_with_no_item_on_the_reserve,
    design(item::NO_ITEM)
);
both_sides!(
    eon_design_with_a_berry_on_the_reserve,
    design(item::BERRY),
    ignore_both = "The receiver keeps the sender’s temporary Mail IDs. See docs/regressions.md."
);

fn portrait(side: Side, survivor: Species) -> Result<()> {
    let mut a = console(
        side,
        mon(EEVEE, [TACKLE]).item(item::PORTRAITMAIL).ot_id(0x1234),
    )?;
    let mut b = console(
        side.other(),
        [mon(survivor, [GROWL]), mon(RAICHU, [THUNDER])],
    )?;
    for emu in [&mut a, &mut b] {
        emu.call("DeletePartyMonMail")?;
    }
    mail::write(&mut a)?;
    let mut t = if side == Player {
        CableClub::new(a, b)?
    } else {
        CableClub::new(b, a)?
    }
    .trade_center()?;
    let r = choose(&mut t, side, Offer(1, Accept), Offer(2, Accept))?;
    confirmed(&r, side, 1, 2, 0);
    let owner = side.other();
    assert_eq!(t.party(owner, Player, 2)?.item, item::PORTRAITMAIL);
    assert_eq!(t.party(owner, Player, 2)?.species, EEVEE);
    t.finish()?;
    let mut consoles = t.into_consoles();
    let b = &mut consoles[owner as usize];
    assert_eq!(b.mail_design(2)?, "LoadPortraitMailGFX");
    assert_eq!(b.species_at("wCurPartySpecies")?, EEVEE);
    Ok(())
}
both_sides!(
    portrait_when_the_recipient_also_has_an_eevee,
    portrait(EEVEE)
);
both_sides!(
    portrait_when_the_recipient_has_a_pikachu,
    portrait(PIKACHU),
    ignore_both = "The receiver keeps the sender’s temporary Mail IDs. See docs/regressions.md."
);
