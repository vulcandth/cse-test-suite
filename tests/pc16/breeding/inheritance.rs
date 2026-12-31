//! Both parents know the same move in the first group. This isolates the
//! child's move list and TM compatibility from the choice of father.
use super::*;

fn shared(reverse: bool, species: Species, movement: Move, pp: u8) -> Result<()> {
    let mut b = start(
        reverse,
        mother(species, [movement]).pp(movement, 1),
        father(species, [movement]).pp(movement, 2),
    )?;
    assert_eq!(receive(&mut b)?, species);
    assert_eq!(attacks(&b)?, [TACKLE, TAIL_WHIP, movement]);
    assert_eq!(b.read::<4>("wPartyMon2PP")?, [35, 30, pp, 0]);
    Ok(())
}

// Egg moves in each species’ own list.
orders!(eevee_flail, shared(EEVEE, FLAIL, 15));
orders!(squirtle_mirror_coat, shared(SQUIRTLE, MIRROR_COAT, 20));
orders!(squirtle_flail, shared(SQUIRTLE, FLAIL, 15));
orders!(squirtle_haze, shared(SQUIRTLE, HAZE, 30));
orders!(squirtle_mist, shared(SQUIRTLE, MIST, 30));
orders!(squirtle_foresight, shared(SQUIRTLE, FORESIGHT, 40));
gen3_only! {
    orders!(eevee_wish, shared(EEVEE, WISH, 10));
    orders!(eevee_tickle, shared(EEVEE, TICKLE, 20));
    orders!(squirtle_yawn, shared(SQUIRTLE, YAWN, 10));
    orders!(squirtle_mud_sport, shared(SQUIRTLE, MUD_SPORT, 15));
}

// Moves the child could learn at a later level.
orders!(
    eevee_sand_attack,
    shared(EEVEE, SAND_ATTACK, 15),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);
orders!(
    eevee_quick_attack,
    shared(EEVEE, QUICK_ATTACK, 30),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);
orders!(
    eevee_bite,
    shared(EEVEE, BITE, 25),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);
orders!(
    squirtle_bubble,
    shared(SQUIRTLE, BUBBLE, 30),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);
orders!(
    squirtle_water_gun,
    shared(SQUIRTLE, WATER_GUN, 25),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);
orders!(
    squirtle_rapid_spin,
    shared(SQUIRTLE, RAPID_SPIN, 40),
    ignore =
        "The level is used as the ROM bank when checking a shared move. See docs/regressions.md."
);

// Compatible machines. Include the very first TM and the last HM.
core_only! {
    orders!(
        squirtle_dynamicpunch,
        shared(SQUIRTLE, DYNAMICPUNCH, 5),
        ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
    );
    orders!(
        squirtle_whirlpool,
        shared(SQUIRTLE, WHIRLPOOL, 15),
        ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
    );
}
gen3_only! {
    orders!(
        squirtle_focus_punch,
        shared(SQUIRTLE, FOCUS_PUNCH, 20),
        ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
    );
    orders!(
        squirtle_water_pulse,
        shared(SQUIRTLE, WATER_PULSE, 20),
        ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
    );
    orders!(
        squirtle_dive,
        shared(SQUIRTLE, DIVE, 10),
        ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
    );
}

orders!(
    eevee_toxic,
    shared(EEVEE, TOXIC, 10),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);
orders!(
    eevee_shadow_ball,
    shared(EEVEE, SHADOW_BALL, 15),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);
orders!(
    eevee_protect,
    shared(EEVEE, PROTECT, 10),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);
orders!(
    squirtle_surf,
    shared(SQUIRTLE, SURF, 15),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);
orders!(
    squirtle_strength,
    shared(SQUIRTLE, STRENGTH, 15),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);
orders!(
    squirtle_waterfall,
    shared(SQUIRTLE, WATERFALL, 15),
    ignore = "The first TM stops the 16-bit move list scan. See docs/regressions.md."
);

fn defaults(reverse: bool, s: Species, a: Move, b: Move) -> Result<()> {
    let mut b = start(reverse, mother(s, [a]), father(s, [b]))?;
    assert_eq!(receive(&mut b)?, s);
    assert_eq!(attacks(&b)?, [TACKLE, TAIL_WHIP]);
    assert_eq!(b.read::<4>("wPartyMon2PP")?, [35, 30, 0, 0]);
    Ok(())
}

orders!(tackle_only_once, defaults(EEVEE, TACKLE, TACKLE));
orders!(
    tail_whip_only_once,
    defaults(SQUIRTLE, TAIL_WHIP, TAIL_WHIP)
);
orders!(
    only_father_knows_quick_attack,
    defaults(EEVEE, TACKLE, QUICK_ATTACK)
);
orders!(
    only_mother_knows_quick_attack,
    defaults(EEVEE, QUICK_ATTACK, TACKLE)
);
orders!(only_father_knows_bubble, defaults(SQUIRTLE, TACKLE, BUBBLE));
orders!(only_mother_knows_bubble, defaults(SQUIRTLE, BUBBLE, TACKLE));

// Every move appears on both parents. The starting Tackle and Tail Whip
// each give up their slot once the four slots are full.
fn overflow(reverse: bool, moves: &[Move], expected: [Move; 4], pp: [u8; 4]) -> Result<()> {
    let mut b = start(reverse, mother(SQUIRTLE, moves), father(SQUIRTLE, moves))?;
    assert_eq!(receive(&mut b)?, SQUIRTLE);
    assert_eq!(attacks(&b)?, expected);
    assert_eq!(b.read::<4>("wPartyMon2PP")?, pp);
    Ok(())
}

orders!(
    four_moves,
    overflow(
        &[MIST, MIRROR_COAT],
        [TACKLE, TAIL_WHIP, MIST, MIRROR_COAT],
        [35, 30, 30, 20],
    )
);
orders!(
    five_moves,
    overflow(
        &[FLAIL, MIRROR_COAT, HAZE],
        [TAIL_WHIP, FLAIL, MIRROR_COAT, HAZE],
        [30, 15, 20, 30],
    )
);
orders!(
    six_moves,
    overflow(
        &[MIRROR_COAT, HAZE, MIST, FORESIGHT],
        [MIRROR_COAT, HAZE, MIST, FORESIGHT],
        [20, 30, 30, 40],
    )
);
orders!(
    a_duplicate_does_not_displace_a_move,
    overflow(
        &[FLAIL, TACKLE, MIST, MIRROR_COAT],
        [TAIL_WHIP, FLAIL, MIST, MIRROR_COAT],
        [30, 15, 30, 20],
    )
);

// Give just one parent an Egg move. In both generations the father
// passes that move down, even when he is the first parent deposited.
fn one_parent(reverse: bool, s: Species, movement: Move, father_knows: bool) -> Result<()> {
    let (a, b) = if father_knows {
        (TACKLE, movement)
    } else {
        (movement, TACKLE)
    };
    let mut b = start(reverse, mother(s, [a]), father(s, [b]))?;
    assert_eq!(receive(&mut b)?, s);
    let mut expected = vec![TACKLE, TAIL_WHIP];
    if father_knows {
        expected.push(movement);
    }
    assert_eq!(attacks(&b)?, expected);
    Ok(())
}

orders!(
    only_father_knows_flail,
    one_parent(EEVEE, FLAIL, true),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    only_mother_knows_flail,
    one_parent(EEVEE, FLAIL, false),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    only_father_knows_mirror_coat,
    one_parent(SQUIRTLE, MIRROR_COAT, true),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    only_mother_knows_mirror_coat,
    one_parent(SQUIRTLE, MIRROR_COAT, false),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);

// With Ditto, the non-Ditto parent supplies Egg moves only if male.
// Give the Ditto different Defense and Special DVs from the partner.
fn ditto(reverse: bool, male: bool) -> Result<()> {
    let (eevee, ditto) = if male {
        let ditto = mon(DITTO, [TRANSFORM]);
        let ditto = if GEN == 2 { ditto.dvs([0; 6]) } else { ditto };
        (father(EEVEE, [FLAIL]), ditto)
    } else {
        (mother(EEVEE, [FLAIL]), mon(DITTO, [TRANSFORM]))
    };
    let mut b = start(reverse, eevee, ditto)?;
    assert_eq!(receive(&mut b)?, EEVEE);
    let mut expected = vec![TACKLE, TAIL_WHIP];
    if male {
        expected.push(FLAIL);
    }
    assert_eq!(attacks(&b)?, expected);
    Ok(())
}

orders!(a_male_with_ditto, ditto(true));

mod a_female_with_ditto {
    use super::*;

    gen3_regression! {
        "Gen3 reads Ditto’s gender when choosing the move donor. See docs/regressions.md.",
        #[test]
        fn first() -> Result<()> {
            ditto(false, false)
        }
    }

    #[test]
    fn second() -> Result<()> {
        ditto(true, false)
    }
}

gen3_only! {
    // The species and the father are fixed before testing the move index.
    // Wish and Tickle share their low bytes with Cut and Hyper Beam.
    fn alias(reverse: bool, movement: Move, low: Move, high: Move) -> Result<()> {
        assert_eq!(high.id(), low.id() + 256);
        let mut b = start(
            reverse,
            mother(EEVEE, [TACKLE]),
            father(SMEARGLE, [movement]),
        )?;
        b.set("wTempMonGender", b.byte("wBreedMon1Gender")?)?;
        assert_eq!(receive(&mut b)?, EEVEE);
        let mut expected = vec![TACKLE, TAIL_WHIP];
        if movement == high {
            expected.push(high);
        }
        assert_eq!(attacks(&b)?, expected);
        Ok(())
    }

    orders!(cut_is_not_wish, alias(CUT, CUT, WISH));
    orders!(wish_from_smeargle, alias(WISH, CUT, WISH));
    orders!(
        hyper_beam_is_not_tickle,
        alias(HYPER_BEAM, HYPER_BEAM, TICKLE)
    );
    orders!(tickle_from_smeargle, alias(TICKLE, HYPER_BEAM, TICKLE));
}
