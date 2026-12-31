//! The games use different result bytes for the same Day Care pairings.
use super::*;

fn pair(reverse: bool, a: Mon, b: Mon, core: u8, gen3: u8) -> Result<()> {
    let mut b = if reverse {
        deposit(b, a)?
    } else {
        deposit(a, b)?
    };
    b.call("CheckBreedmonCompatibility")?;
    assert_eq!(
        b.byte("wBreedingCompatibility")?,
        if GEN == 2 { core } else { gen3 }
    );
    b.call("DayCare_InitBreeding")?;
    let limit = match (GEN, core, gen3) {
        (2, 254, _) => 80,
        (2, 177, _) => 40,
        (2, 128, _) => 30,
        (2, 51, _) => 10,
        (3, _, 3) => 70,
        (3, _, 2) => 50,
        (3, _, 1) => 20,
        _ => 0,
    };
    assert_eq!(b.byte("wStepsToEgg")? >= 150, limit != 0);
    if limit == 0 {
        b.set("wStepsToEgg", 1)?;
        b.call("DayCareStep")?;
        assert_eq!(b.byte("wStepsToEgg")?, 1);
        assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), 0);
        return Ok(());
    }

    // Exercise the last ordinary step and both sides of the draw limit.
    b.set("wStepsToEgg", 2)?;
    let before = experience(&b)?;
    b.call("DayCareStep")?;
    assert_eq!(b.byte("wStepsToEgg")?, 1);
    assert_eq!(experience(&b)?, before.map(|xp| xp + 1));
    b.day_care_roll(limit)?;
    assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), WAITING);
    b.set("wStepsToEgg", 1)?;
    b.day_care_roll(limit - 1)?;
    assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), HAS_EGG);
    assert_eq!(experience(&b)?, before.map(|xp| xp + 3));
    Ok(())
}

fn experience(b: &Emulator) -> Result<[u32; 2]> {
    let exp = |[hi, mid, lo]: [u8; 3]| u32::from_be_bytes([0, hi, mid, lo]);
    Ok([exp(b.read("wBreedMon1Exp")?), exp(b.read("wBreedMon2Exp")?)])
}

fn same_trainer(s: Species) -> Mon {
    father(s, [TACKLE]).ot_id(0x1122)
}

fn ditto() -> Mon {
    mon(DITTO, [TRANSFORM]).ot_id(0x2233)
}

orders!(
    same_species_different_trainers,
    pair(mother(EEVEE, [TACKLE]), father(EEVEE, [TACKLE]), 254, 3)
);
orders!(
    same_species_one_trainer,
    pair(mother(EEVEE, [TACKLE]), same_trainer(EEVEE), 177, 2)
);
orders!(
    different_species_different_trainers,
    pair(mother(EEVEE, [TACKLE]), father(MEOWTH, [SCRATCH]), 128, 2)
);
orders!(
    different_species_one_trainer,
    pair(mother(SQUIRTLE, [TACKLE]), same_trainer(BULBASAUR), 51, 1)
);
orders!(
    one_group_in_common,
    pair(
        mother(SQUIRTLE, [TACKLE]),
        father(CHARMANDER, [SCRATCH]),
        128,
        2
    )
);
orders!(
    no_common_group,
    pair(mother(EEVEE, [TACKLE]), father(MAGIKARP, [SPLASH]), 0, 0)
);
orders!(
    two_males,
    pair(father(EEVEE, [TACKLE]), father(MEOWTH, [SCRATCH]), 0, 0)
);
orders!(
    two_females,
    pair(mother(EEVEE, [TACKLE]), mother(MEOWTH, [SCRATCH]), 0, 0)
);
orders!(two_ditto, pair(ditto(), ditto(), 0, 0));
orders!(
    ditto_with_a_female,
    pair(mother(EEVEE, [TACKLE]), ditto(), 128, 2)
);
orders!(
    ditto_with_a_genderless_parent,
    pair(mother(MAGNEMITE, [TACKLE]), ditto(), 128, 2)
);
orders!(
    ditto_with_a_baby,
    pair(mother(PICHU, [THUNDERSHOCK]), ditto(), 0, 0)
);
orders!(
    two_genderless_parents,
    pair(
        mother(MAGNEMITE, [TACKLE]),
        father(MAGNEMITE, [TACKLE]),
        0,
        0
    )
);
orders!(
    a_baby_and_an_adult,
    pair(
        mother(PICHU, [THUNDERSHOCK]),
        father(PIKACHU, [THUNDERSHOCK]),
        0,
        0
    )
);

fn related(defense: u8, special: u8) -> Mon {
    let m = father(EEVEE, [TACKLE]);
    if GEN == 2 {
        let hp = 10 + ((defense & 1) << 2) + (special & 1);
        m.dvs([hp, 15, defense, 15, special, special])
    } else {
        // Keep the same differences in the corresponding IVs. Gen3
        // no longer excludes a pair based on Defense and Special.
        m.ivs([31, 31, 31 - defense, 31, 31 - special, 31 - special])
    }
}

orders!(
    equal_defense_and_special,
    pair(mother(EEVEE, [TACKLE]), related(0, 0), 255, 3)
);
orders!(
    special_differs_by_eight,
    pair(mother(EEVEE, [TACKLE]), related(0, 8), 255, 3)
);
orders!(
    special_differs_by_one,
    pair(mother(EEVEE, [TACKLE]), related(0, 1), 254, 3)
);
orders!(
    defense_differs_by_one,
    pair(mother(EEVEE, [TACKLE]), related(1, 0), 254, 3)
);
