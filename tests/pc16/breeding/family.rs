//! The offspring comes from the mother's family, or from the non-Ditto parent.
use super::*;

fn child(reverse: bool, a: Species, b: Species, expected: Species) -> Result<()> {
    let mut b = start(reverse, mother(a, [TACKLE]), father(b, [GROWL]))?;
    assert_eq!(receive(&mut b)?, expected);
    assert_eq!(b.byte("wBreedMotherOrNonDitto")?, u8::from(reverse));
    Ok(())
}

orders!(
    eevee_and_meowth,
    child(EEVEE, MEOWTH, EEVEE),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    meowth_and_eevee,
    child(MEOWTH, EEVEE, MEOWTH),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    squirtle_and_charmander,
    child(SQUIRTLE, CHARMANDER, SQUIRTLE),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    charmander_and_squirtle,
    child(CHARMANDER, SQUIRTLE, CHARMANDER),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    vaporeon_and_meowth,
    child(VAPOREON, MEOWTH, EEVEE),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);
orders!(
    wartortle_and_charmander,
    child(WARTORTLE, CHARMANDER, SQUIRTLE),
    ignore_gen3 = "Gen3 checks a stale gender when selecting the mother. See docs/regressions.md."
);

// Change only the scratch gender to the first parent's value before generation.
gen3_only! {
    fn scratch(
        reverse: bool,
        mother_species: Species,
        father_species: Species,
        expected: Species,
    ) -> Result<()> {
        let mut b = start(
            reverse,
            mother(mother_species, [TACKLE]),
            father(father_species, [GROWL]),
        )?;
        b.set("wTempMonGender", b.byte("wBreedMon1Gender")?)?;
        assert_eq!(receive(&mut b)?, expected);
        assert_eq!(b.byte("wBreedMotherOrNonDitto")?, u8::from(reverse));
        Ok(())
    }

    orders!(
        eevee_with_first_gender_loaded,
        scratch(EEVEE, MEOWTH, EEVEE)
    );
    orders!(
        meowth_with_first_gender_loaded,
        scratch(MEOWTH, EEVEE, MEOWTH)
    );
    orders!(
        squirtle_with_first_gender_loaded,
        scratch(SQUIRTLE, CHARMANDER, SQUIRTLE)
    );
    orders!(
        charmander_with_first_gender_loaded,
        scratch(CHARMANDER, SQUIRTLE, CHARMANDER)
    );
    orders!(
        vaporeon_with_first_gender_loaded,
        scratch(VAPOREON, MEOWTH, EEVEE)
    );
    orders!(
        wartortle_with_first_gender_loaded,
        scratch(WARTORTLE, CHARMANDER, SQUIRTLE)
    );
}

fn non_ditto(reverse: bool, s: Species, expected: Species) -> Result<()> {
    let mut b = start(reverse, mother(s, [TACKLE]), father(DITTO, [TRANSFORM]))?;
    assert_eq!(receive(&mut b)?, expected);
    assert_eq!(b.byte("wBreedMotherOrNonDitto")?, u8::from(reverse));
    Ok(())
}

orders!(ditto_and_eevee, non_ditto(EEVEE, EEVEE));
orders!(ditto_and_vaporeon, non_ditto(VAPOREON, EEVEE));
orders!(ditto_and_wartortle, non_ditto(WARTORTLE, SQUIRTLE));
orders!(ditto_and_venusaur, non_ditto(VENUSAUR, BULBASAUR));
orders!(ditto_and_magneton, non_ditto(MAGNETON, MAGNEMITE));
orders!(ditto_and_raichu, non_ditto(RAICHU, PICHU));
orders!(ditto_and_togetic, non_ditto(TOGETIC, TOGEPI));
gen3_only! {
    orders!(ditto_and_sceptile, non_ditto(SCEPTILE, TREECKO));
    orders!(ditto_and_swampert, non_ditto(SWAMPERT, MUDKIP));
    orders!(ditto_and_blaziken, non_ditto(BLAZIKEN, TORCHIC));
}
