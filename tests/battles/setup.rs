use crate::support::prelude::*;

mod commands;

#[test]
fn both_leads_retain_their_party_data() -> Result<()> {
    let lead = mon(EEVEE, [TACKLE, GROWL, SPLASH])
        .level(43)
        .hp(61)
        .pp(GROWL, 5)
        .item(item::BERRY);
    let b = Battle::new(lead.clone(), lead)?;
    for side in [Player, Opponent] {
        let m = b.state().active(side);
        assert_eq!(m.species, EEVEE);
        assert_eq!(m.level, 43);
        assert_eq!(m.hp, 61);
        assert_eq!(m.pp(GROWL), 5);
        assert_eq!(m.pp(SPLASH), 40);
        assert_eq!(m.types, [types::NORMAL; 2]);
        assert_eq!(m.item, item::BERRY);
        assert_eq!(m.member, b.party(side, 1)?);
    }
    Ok(())
}

#[test]
fn an_egg_and_a_fainted_reserve_are_distinct() -> Result<()> {
    let b = Battle::new(
        [
            mon(MEW, [GROWL]),
            egg(EEVEE, [TACKLE]),
            mon(EEVEE, [TACKLE]).hp(0),
        ],
        mon(MEW, [SPLASH]),
    )?;
    assert!(b.party(Player, 2)?.is_egg);
    assert!(!b.party(Player, 2)?.fainted());
    assert!(b.party(Player, 3)?.fainted());
    Ok(())
}

core_only! {
    #[test]
    fn rejects_gen3_species_and_moves(){
        let target=mon(EEVEE,[SPLASH]);
        assert!(Battle::new(mon(COMBUSKEN,[TACKLE]),target.clone()).is_err());
        assert!(Battle::new(mon(EEVEE,[NATURE_POWER]),target).is_err());
    }
}
gen3_only! {
    #[test]
    fn ids_above_255_survive_the_trip_through_battle_ram()->Result<()>{
        let b=Battle::new(mon(COMBUSKEN,[NATURE_POWER]).item(item::BERRY),mon(EEVEE,[SPLASH]))?;
        let m=b.player();
        assert_eq!(m.species,COMBUSKEN);
        assert_eq!(m.moves[0],NATURE_POWER);
        assert_eq!(m.item,item::BERRY);
        Ok(())
    }
}
