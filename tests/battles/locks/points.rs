use super::*;
use crate::support::{bag, sides::held};

fn start(side: Side, movement: Move, upgrades: u8, maximum: u8) -> Result<()> {
    let user = mon(EEVEE, [GROWL, WATER_GUN, TAIL_WHIP, movement]).pp_ups(movement, upgrades);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let active = b.state().active(side);
    assert_eq!(active.pp(movement), maximum);
    assert_eq!(active.pp_ups(movement), upgrades);
    assert_eq!(active.pp_ups(GROWL), 0);
    assert_eq!(b.party(side, 1)?.pp_ups(movement), upgrades);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side).pp(movement), maximum - 1);
    assert_eq!(b.party(side, 1)?.pp(movement), maximum - 1);
    assert_eq!(b.party(side, 1)?.pp_ups(movement), upgrades);
    Ok(())
}

both_sides!(tackle_has_35_pp_with_0_upgrades, start(TACKLE, 0, 35));
both_sides!(tackle_has_42_pp_with_1_upgrades, start(TACKLE, 1, 42));
both_sides!(tackle_has_49_pp_with_2_upgrades, start(TACKLE, 2, 49));
both_sides!(tackle_has_56_pp_with_3_upgrades, start(TACKLE, 3, 56));
both_sides!(fire_blast_has_5_pp_with_0_upgrades, start(FIRE_BLAST, 0, 5));
both_sides!(fire_blast_has_6_pp_with_1_upgrades, start(FIRE_BLAST, 1, 6));
both_sides!(fire_blast_has_7_pp_with_2_upgrades, start(FIRE_BLAST, 2, 7));
both_sides!(fire_blast_has_8_pp_with_3_upgrades, start(FIRE_BLAST, 3, 8));
both_sides!(leer_has_30_pp_with_0_upgrades, start(LEER, 0, 30));
both_sides!(leer_has_36_pp_with_1_upgrades, start(LEER, 1, 36));
both_sides!(leer_has_42_pp_with_2_upgrades, start(LEER, 2, 42));
both_sides!(leer_has_48_pp_with_3_upgrades, start(LEER, 3, 48));
core_only! {
    both_sides!(splash_has_40_pp_with_0_upgrades, start(SPLASH, 0, 40));
    both_sides!(splash_has_47_pp_with_1_upgrades, start(SPLASH, 1, 47));
    both_sides!(splash_has_54_pp_with_2_upgrades, start(SPLASH, 2, 54));
    both_sides!(splash_has_61_pp_with_3_upgrades, start(SPLASH, 3, 61));
}

fn berry(side: Side, upgrades: u8, pp: u8, supply: Item, expected: u8, after: Item) -> Result<()> {
    let user = mon(MEW, [FIRE_BLAST])
        .pp_ups(FIRE_BLAST, upgrades)
        .pp(FIRE_BLAST, pp)
        .item(supply);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, FIRE_BLAST, SPLASH)?;
    assert_eq!(t.after.active(side).pp(FIRE_BLAST), expected);
    assert_eq!(t.after.active(side).pp_ups(FIRE_BLAST), upgrades);
    assert_eq!(b.party(side, 1)?.pp_ups(FIRE_BLAST), upgrades);
    assert_eq!(b.party(side, 1)?.pp(FIRE_BLAST), expected);
    held(&b, side, after)
}

use item::{MYSTERYBERRY, NO_ITEM};
both_sides!(
    mysteryberry_restores_five_and_keeps_0_upgrades,
    berry(0, 1, MYSTERYBERRY, 5, NO_ITEM)
);
both_sides!(
    mysteryberry_restores_five_and_keeps_1_upgrades,
    berry(1, 1, MYSTERYBERRY, 5, NO_ITEM)
);
both_sides!(
    mysteryberry_restores_five_and_keeps_2_upgrades,
    berry(2, 1, MYSTERYBERRY, 5, NO_ITEM)
);
both_sides!(
    mysteryberry_restores_five_and_keeps_3_upgrades,
    berry(3, 1, MYSTERYBERRY, 5, NO_ITEM)
);

both_sides!(
    mysteryberry_waits_at_one_pp,
    berry(3, 2, MYSTERYBERRY, 1, MYSTERYBERRY)
);
both_sides!(
    last_pp_keeps_three_upgrades_without_a_berry,
    berry(3, 1, NO_ITEM, 0, NO_ITEM)
);

core_only! {
    const ELIXIR: Item = item::ELIXER;
    const MAX_ELIXIR: Item = item::MAX_ELIXER;
}
gen3_only! {
    const ELIXIR: Item = item::ELIXIR;
    const MAX_ELIXIR: Item = item::MAX_ELIXIR;
}

// Use 35 PP as the shared high end. Its 56 PP maximum fits in both
// games and avoids imposing Crystal's 61 PP limit on Generation III.
fn supply(supply: Item, pp: u8, expected: u8, other: u8) -> Result<()> {
    let user = mon(MEW, [LEER, TACKLE])
        .pp_ups(LEER, 1)
        .pp(LEER, 32)
        .pp(TACKLE, pp)
        .pp_ups(TACKLE, 3);
    let mut b = bag::stock(user, supply)?;
    if matches!(supply, item::ETHER | item::MAX_ETHER) {
        b.choose_move(TACKLE);
    }
    b.turn(use_item(supply), SPLASH)?;
    assert_eq!(b.quantity(supply)?, 0);
    let party = b.party(Player, 1)?;
    for user in [&b.player().member, &party] {
        assert_eq!(user.pp(TACKLE), expected);
        assert_eq!(user.pp_ups(TACKLE), 3);
        assert_eq!(user.pp(LEER), other);
        assert_eq!(user.pp_ups(LEER), 1);
    }
    Ok(())
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn ether_restores_ten_above_base_pp() -> Result<()> {
        supply(item::ETHER, 42, 52, 32)
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn ether_stops_at_56_pp() -> Result<()> {
        supply(item::ETHER, 52, 56, 32)
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn max_ether_restores_only_the_selected_move() -> Result<()> {
        supply(item::MAX_ETHER, 42, 56, 32)
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn elixir_respects_both_upgraded_limits() -> Result<()> {
        supply(ELIXIR, 52, 56, 36)
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn elixir_restores_ten_when_the_limit_permits() -> Result<()> {
        supply(ELIXIR, 42, 52, 36)
    }
}

gen3_regression! {
    "PP writes overlap IVs and personality. See docs/regressions.md.",
    #[test]
    fn max_elixir_restores_both_upgraded_moves() -> Result<()> {
        supply(MAX_ELIXIR, 0, 56, 36)
    }
}
