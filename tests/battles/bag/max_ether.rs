use crate::support::bag;
use crate::support::prelude::*;

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_full_pp_to_tackle() -> Result<()> {
        let b = bag::restore_pp(item::MAX_ETHER, Some(TACKLE))?;
        assert_eq!(b.player().pp(TACKLE), 35);
        Ok(())
    }
}

#[test]
fn leaves_the_other_move_unchanged() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ETHER, Some(TACKLE))?;
    assert_eq!(b.player().pp(GROWL), 2);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::MAX_ETHER)?;
    b.choose_move(TACKLE)
        .expect_refusal(use_item(item::MAX_ETHER))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::MAX_ETHER)?, 1);
    Ok(())
}

#[test]
fn party_record_gets_the_restored_pp() -> Result<()> {
    let b = bag::restore_pp(item::MAX_ETHER, Some(TACKLE))?;
    assert_eq!(b.party(Player, 1)?.pp(TACKLE), 35);
    Ok(())
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restoring_the_active_member_preserves_its_inherited_data() -> Result<()> {
        bag::pp_target(item::MAX_ETHER, Some(TACKLE), 1, 35)
    }
}

#[test]
fn restoring_a_reserve_preserves_the_active_member() -> Result<()> {
    bag::pp_target(item::MAX_ETHER, Some(TACKLE), 2, 35)
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_the_last_move_slot() -> Result<()> {
        let b = bag::restore_pp(item::MAX_ETHER, Some(LEER))?;
        assert_eq!(b.party(Player, 1)?.pp(LEER), 30);
        assert_eq!(b.player().pp(LEER), 30);
        Ok(())
    }
}
