use super::*;

fn matchup(side: Side, species: Species, attack: Move, reply: Move, returns: bool) -> Result<()> {
    let mut b = battle(side, mon(LAPRAS, [reply]), mon(species, [attack]))?;
    let t = play(&mut b, side, reply, attack)?;
    response(&t, side, attack, reply, returns);
    Ok(())
}
both_sides!(
    counter_against_gengar,
    matchup(GENGAR, TACKLE, COUNTER, false)
);
both_sides!(
    counter_against_misdreavus,
    matchup(MISDREAVUS, TACKLE, COUNTER, false)
);
both_sides!(
    counter_against_snorlax,
    matchup(SNORLAX, TACKLE, COUNTER, true)
);
both_sides!(counter_against_muk, matchup(MUK, TACKLE, COUNTER, true));
both_sides!(
    counter_against_vaporeon,
    matchup(VAPOREON, TACKLE, COUNTER, true)
);
both_sides!(counter_against_mew, matchup(MEW, TACKLE, COUNTER, true));
both_sides!(counter_against_onix, matchup(ONIX, TACKLE, COUNTER, true));
both_sides!(
    mirror_coat_against_umbreon,
    matchup(UMBREON, WATER_GUN, MIRROR_COAT, false)
);
both_sides!(
    mirror_coat_against_houndour,
    matchup(HOUNDOUR, WATER_GUN, MIRROR_COAT, false)
);
both_sides!(
    mirror_coat_against_snorlax,
    matchup(SNORLAX, WATER_GUN, MIRROR_COAT, true)
);
both_sides!(
    mirror_coat_against_muk,
    matchup(MUK, WATER_GUN, MIRROR_COAT, true)
);
both_sides!(
    mirror_coat_against_vaporeon,
    matchup(VAPOREON, WATER_GUN, MIRROR_COAT, true)
);
both_sides!(
    mirror_coat_against_mew,
    matchup(MEW, WATER_GUN, MIRROR_COAT, true)
);
both_sides!(
    mirror_coat_against_machamp,
    matchup(MACHAMP, WATER_GUN, MIRROR_COAT, true)
);

fn blocked(side: Side, target: Species, attack: Move, reply: Move) -> Result<()> {
    let mut b = battle(side, mon(target, [reply]), mon(MEW, [attack]))?;
    let t = play(&mut b, side, reply, attack)?;
    assert!(t.hits.is_empty());
    check(&t, side, reply, 0);
    Ok(())
}
both_sides!(
    counter_rejects_an_ineffective_attack,
    blocked(GASTLY, TACKLE, COUNTER)
);
both_sides!(
    mirror_coat_rejects_an_ineffective_attack,
    blocked(SANDSHREW, THUNDERSHOCK, MIRROR_COAT)
);

fn identify(
    side: Side,
    setup: Move,
    reply: Move,
    attacker: Species,
    attack: Move,
    returns: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(LAPRAS, [reply, FORESIGHT, SPLASH]),
        mon(attacker, [attack, SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, reply, attack)?;
    response(&t, side, attack, reply, returns);
    Ok(())
}
both_sides!(
    identified_ghost_takes_counter,
    identify(FORESIGHT, COUNTER, GENGAR, TACKLE, true)
);
both_sides!(
    unidentified_ghost_blocks_counter,
    identify(SPLASH, COUNTER, GENGAR, TACKLE, false)
);
both_sides!(
    identified_dark_still_blocks_mirror_coat,
    identify(FORESIGHT, MIRROR_COAT, UMBREON, WATER_GUN, false)
);
both_sides!(
    unidentified_dark_blocks_mirror_coat,
    identify(SPLASH, MIRROR_COAT, UMBREON, WATER_GUN, false)
);
