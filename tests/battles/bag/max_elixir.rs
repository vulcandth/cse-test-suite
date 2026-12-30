use crate::support::bag;
use crate::support::prelude::*;

core_only! { const SUPPLY: Item = item::MAX_ELIXER; }
gen3_only! { const SUPPLY: Item = item::MAX_ELIXIR; }

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_full_pp_to_tackle() -> Result<()> {
        let b = bag::restore_pp(SUPPLY, None)?;
        assert_eq!(b.player().pp(TACKLE), 35);
        Ok(())
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn also_restores_growl() -> Result<()> {
        let b = bag::restore_pp(SUPPLY, None)?;
        assert_eq!(b.player().pp(GROWL), 40);
        Ok(())
    }
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), SUPPLY)?;
    b.expect_refusal(use_item(SUPPLY)).turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(SUPPLY)?, 1);
    Ok(())
}

#[test]
fn party_record_gets_the_restored_pp() -> Result<()> {
    let b = bag::restore_pp(SUPPLY, None)?;
    assert_eq!(b.party(Player, 1)?.pp(TACKLE), 35);
    Ok(())
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restoring_the_active_member_preserves_its_inherited_data() -> Result<()> {
        bag::pp_target(SUPPLY, None, 1, 35)
    }
}

#[test]
fn restoring_a_reserve_preserves_the_active_member() -> Result<()> {
    bag::pp_target(SUPPLY, None, 2, 35)
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_the_last_move_slot() -> Result<()> {
        let b = bag::restore_pp(SUPPLY, None)?;
        assert_eq!(b.party(Player, 1)?.pp(LEER), 30);
        assert_eq!(b.player().pp(LEER), 30);
        Ok(())
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_the_third_move_slot() -> Result<()> {
        let b = bag::restore_pp(SUPPLY, None)?;
        assert_eq!(b.party(Player, 1)?.pp(SPLASH), 40);
        assert_eq!(b.player().pp(SPLASH), 40);
        Ok(())
    }
}
