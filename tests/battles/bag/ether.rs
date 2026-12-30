use crate::support::bag;
use crate::support::prelude::*;

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn adds_ten_pp_to_tackle() -> Result<()> {
        let b = bag::restore_pp(item::ETHER, Some(TACKLE))?;
        assert_eq!(b.player().pp(TACKLE), 13);
        Ok(())
    }
}

#[test]
fn leaves_the_other_move_unchanged() -> Result<()> {
    let b = bag::restore_pp(item::ETHER, Some(TACKLE))?;
    assert_eq!(b.player().pp(GROWL), 2);
    Ok(())
}

#[test]
fn stays_in_the_bag_at_full_pp() -> Result<()> {
    let mut b = bag::stock(mon(MEW, [SPLASH, TACKLE]), item::ETHER)?;
    b.choose_move(TACKLE)
        .expect_refusal(use_item(item::ETHER))
        .turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(item::ETHER)?, 1);
    Ok(())
}

#[test]
fn party_record_gets_the_restored_pp() -> Result<()> {
    let b = bag::restore_pp(item::ETHER, Some(TACKLE))?;
    assert_eq!(b.party(Player, 1)?.pp(TACKLE), 13);
    Ok(())
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restoring_the_active_member_preserves_its_inherited_data() -> Result<()> {
        bag::pp_target(item::ETHER, Some(TACKLE), 1, 13)
    }
}

#[test]
fn restoring_a_reserve_preserves_the_active_member() -> Result<()> {
    bag::pp_target(item::ETHER, Some(TACKLE), 2, 13)
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn restores_the_last_move_slot() -> Result<()> {
        let b = bag::restore_pp(item::ETHER, Some(LEER))?;
        assert_eq!(b.party(Player, 1)?.pp(LEER), 15);
        assert_eq!(b.player().pp(LEER), 15);
        Ok(())
    }
}
