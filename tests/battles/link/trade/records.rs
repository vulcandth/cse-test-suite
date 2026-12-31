//! Permanent fields follow the member. Only ordinary friendship resets.
use super::*;

fn detailed() -> Mon {
    let m = mon(PIKACHU, [THUNDERBOLT, QUICK_ATTACK, SPLASH, TACKLE])
        .level(37)
        .xp_to_next(5)
        .item(item::LEFTOVERS)
        .status(Status::Paralysis)
        .hp(7)
        .happiness(222)
        .pp_ups(THUNDERBOLT, 2)
        .pp(THUNDERBOLT, 1)
        .pp(SPLASH, 0)
        .pp_ups(TACKLE, 3)
        .caught_location(19)
        .caught_level(17)
        .pokerus(0x24)
        .ot_id(0xfefe);
    if crate::GEN == 3 {
        m.ivs([31, 29, 30, 31, 27, 30])
            .nature(nature::MODEST)
            .female(true)
            .caught_ball(item::GREAT_BALL)
    } else {
        m.dvs([11, 15, 14, 13, 11, 11])
    }
}

fn details(side: Side, accept: bool) -> Result<()> {
    let mut t = begin(side, detailed(), mon(EEVEE, [TACKLE]).happiness(1))?;
    let mut a = t.party(side, Player, 1)?;
    let mut b = t.party(side.other(), Player, 1)?;
    let sender = t.emulator(side);
    let exp = sender.read::<3>("wPartyMon1Exp")?;
    let captured = sender.read::<2>("wPartyMon1CaughtLevel")?;
    let ball = if crate::GEN == 3 {
        Some(sender.byte("wPartyMon1CaughtBall")?)
    } else {
        None
    };
    let r = choose(
        &mut t,
        side,
        Offer(1, if accept { Accept } else { Back }),
        Offer(1, Accept),
    )?;
    assert_eq!(r.completed, accept);
    let receiver = if accept { side.other() } else { side };
    assert_eq!((a.happiness, b.happiness), (222, 1));
    if accept {
        a.happiness = 70;
        b.happiness = 70;
    }
    assert_eq!(t.party(receiver, Player, 1)?, a);
    assert_eq!(t.party(receiver.other(), Player, 1)?, b);
    let emu = t.emulator(receiver);
    assert_eq!(emu.read::<3>("wPartyMon1Exp")?, exp);
    assert_eq!(emu.read::<2>("wPartyMon1CaughtLevel")?, captured);
    assert_eq!(emu.byte("wPartyMon1PokerusStatus")?, 0x24);
    assert_eq!(emu.word("wPartyMon1ID")?, 0xfefe);
    assert_eq!((a.hp, a.status), (7, Status::Paralysis));
    assert_eq!(a.pp(THUNDERBOLT), 1);
    assert_eq!(a.pp(SPLASH), 0);
    assert_eq!(a.pp_ups(TACKLE), 3);
    if let Some(ball) = ball {
        assert_ne!(ball, 0);
        assert_eq!(emu.byte("wPartyMon1CaughtBall")?, ball);
    }
    mirrored(&t)
}
both_sides!(
    a_trade_resets_friendship_and_preserves_the_member,
    details(true)
);
both_sides!(
    a_canceled_trade_keeps_both_friendship_values,
    details(false)
);

fn last(side: Side) -> Result<()> {
    let mut sender = vec![mon(EEVEE, [TACKLE]); 5];
    sender.push(detailed());
    let mut t = begin(side, sender, vec![mon(RAICHU, [THUNDER]); 6])?;
    let label = if crate::GEN == 3 {
        "wPartyMon6IVs"
    } else {
        "wPartyMon6DVs"
    };
    let before = t.emulator(side).read::<2>(label)?;
    assert!(before.contains(&0xfe));
    let id = t.emulator(side).word("wPartyMon6ID")?;
    assert_eq!(id, 0xfefe);
    confirmed(&t.trade(6, 6)?, side, 6, 6, 0);
    let emu = t.emulator(side.other());
    assert_eq!(emu.read::<2>(label)?, before);
    assert_eq!(emu.word("wPartyMon6ID")?, id);
    if crate::GEN == 3 {
        assert_eq!(emu.read::<4>(label)?, [125, 254, 123, 254]);
        assert_eq!(
            emu.read::<2>("wPartyMon6Personality")?,
            [nature::MODEST.id(), 0x81]
        );
    }
    mirrored(&t)
}
both_sides!(reserved_bytes_in_the_last_members_genetic_data, last());

fn registration(side: Side, accept: bool, egg_member: bool) -> Result<()> {
    let species = PICHU;
    let received = if egg_member {
        egg(species, [THUNDERSHOCK]).happiness(12)
    } else {
        mon(species, [THUNDERSHOCK])
    };
    let mut t = begin(
        side,
        [mon(EEVEE, [TACKLE]), mon(ONIX, [BIND])],
        [mon(RAICHU, [THUNDER]), received],
    )?;
    assert!(!t.emulator(side).seen(species)?);
    assert!(!t.emulator(side).caught(species)?);
    let r = choose(
        &mut t,
        side,
        Offer(1, if accept { Accept } else { Cancel }),
        Offer(2, Accept),
    )?;
    assert_eq!(r.completed, accept);
    assert_eq!(t.emulator(side).seen(species)?, accept && !egg_member);
    assert_eq!(t.emulator(side).caught(species)?, accept && !egg_member);
    if egg_member {
        prompt(&r, side, "EEVEE", "EGG");
        if accept {
            let new = t.party(side, Player, 2)?;
            assert!(new.is_egg);
            assert_eq!(new.species, PICHU);
            assert_eq!(new.happiness, 12);
        }
    }
    mirrored(&t)
}
both_sides!(a_received_species_is_registered, registration(true, false));
both_sides!(
    viewing_a_species_offer_never_registers_it,
    registration(false, false)
);
both_sides!(
    an_egg_keeps_its_cycles_without_registration,
    registration(true, true)
);
both_sides!(
    the_prompt_hides_the_unhatched_species,
    registration(false, true)
);

fn named(side: Side, initial: &str, expected: &str) -> Result<()> {
    let mut sender = console(side, mon(KADABRA, [CONFUSION]).ot_id(0x12fe))?;
    sender.write("wPartyMon1Nickname", &name(initial))?;
    sender.write("wPartyMon1OT", &name("ABIGAIL"))?;
    let peer = console(side.other(), mon(RAICHU, [THUNDER]))?;
    let mut t = if side == Player {
        CableClub::new(sender, peer)?
    } else {
        CableClub::new(peer, sender)?
    }
    .trade_center()?;
    confirmed(&t.trade(1, 1)?, side, 1, 1, 0);
    assert_eq!(t.party(side.other(), Player, 1)?.species, ALAKAZAM);
    for (console, prefix) in [(side.other(), "wPartyMon1"), (side, "wOTPartyMon1")] {
        let b = t.emulator(console);
        let got = b.read::<11>(&format!("{prefix}Nickname"))?;
        assert_eq!(&got[..=expected.len()], &name(expected)[..=expected.len()]);
        assert_eq!(b.read(&format!("{prefix}OT"))?, name("ABIGAIL"));
        assert_eq!(b.word(&format!("{prefix}ID"))?, 0x12fe);
    }
    mirrored(&t)
}
both_sides!(
    trade_evolution_updates_the_species_name,
    named("KADABRA", "ALAKAZAM")
);
both_sides!(
    a_custom_ten_character_nickname_keeps_its_last_letter,
    named("ZYXWVUTSRQ", "ZYXWVUTSRQ")
);

fn restore(side: Side, backup: bool, cancel: bool) -> Result<()> {
    let mut t = begin(side, detailed(), mon(EEVEE, [TACKLE]))?;
    confirmed(&t.trade(1, 1)?, side, 1, 1, 0);
    if cancel {
        let r = t.offer(Offer(1, Back), Offer(1, Accept))?;
        assert!(!r.completed);
        wire(&r, Player, &[(0, 0), (1, 2)]);
    }
    let receiver = side.other();
    let expected = t.emulator(receiver).read::<6>("wPartyMon1Species")?;
    let expected_pp = t.emulator(receiver).read::<4>("wPartyMon1PP")?;
    assert_eq!(t.party(receiver, Player, 1)?.species, PIKACHU);
    assert!(t.finish()?.closed);
    let mut consoles = t.into_consoles();
    let b = &mut consoles[receiver as usize];
    b.write("wPartyMon1Species", &[0; 6])?;
    b.write("wPartyMon1PP", &[0; 4])?;
    b.put_word("wPartyMon1ID", 0)?;
    b.set("wPartyCount", 0)?;
    b.call(if backup {
        "LoadBackupPokemonData"
    } else {
        "LoadPokemonData"
    })?;
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.read("wPartyMon1Species")?, expected);
    assert_eq!(b.read("wPartyMon1PP")?, expected_pp);
    assert_eq!(b.word("wPartyMon1ID")?, 0xfefe);
    assert_eq!(b.word("wPartyMon1HP")?, 7);
    assert_eq!(b.byte("wPartyMon1Happiness")?, 70);
    Ok(())
}
both_sides!(
    the_primary_save_contains_the_received_member,
    restore(false, false)
);
both_sides!(
    the_backup_contains_the_received_member,
    restore(true, false)
);
both_sides!(
    canceling_the_return_keeps_the_first_save,
    restore(false, true)
);
both_sides!(
    canceling_the_return_keeps_the_first_backup,
    restore(true, true)
);
