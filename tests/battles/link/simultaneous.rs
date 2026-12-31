//! Both last members faint. The Generation II games record a draw.
use super::results::{DRAW, LOSS, WIN, finish};
use super::*;

fn final_pair(side: Side, movement: Move) -> Result<()> {
    let user = if movement == STRUGGLE {
        mon(RAICHU, [TACKLE]).pp(TACKLE, 0)
    } else {
        mon(RAICHU, [movement])
    };
    let (target, reply) = if movement == DESTINY_BOND {
        (mon(SNORLAX, [TACKLE]), TACKLE)
    } else {
        (mon(SNORLAX, [SPLASH]).hp(1), SPLASH)
    };
    let mut b = start(side, user.hp(1), target)?;
    let t = play(&mut b, side, movement, reply)?;
    assert_eq!(t.view(side).messages.moves()[0], (Player, movement));
    for console in [Player, Opponent] {
        let v = t.view(console);
        assert_eq!((v.after.player.hp, v.after.opponent.hp), (0, 0));
        assert_eq!(v.after.outcome, Outcome::Draw);
        v.messages.assert_has("BattleText_EnemyMonFainted");
        v.messages.assert_has("BattleText_MonFainted");
        v.messages.assert_has("TiedAgainstText");
        v.messages.assert_absent("LostAgainstText");
    }
    synced(&t);
    finish(&mut b, side, DRAW, DRAW)
}
both_sides!(explosion_with_two_faints_is_a_draw, final_pair(EXPLOSION));
both_sides!(
    selfdestruct_with_two_faints_is_a_draw,
    final_pair(SELFDESTRUCT)
);
both_sides!(
    destiny_bond_with_two_faints_is_a_draw,
    final_pair(DESTINY_BOND)
);
both_sides!(
    double_edge_with_two_faints_is_a_draw,
    final_pair(DOUBLE_EDGE)
);
both_sides!(struggle_with_two_faints_is_a_draw, final_pair(STRUGGLE));

fn survives(side: Side, movement: Move) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [movement]).hp(1), wall())?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let v = t.view(side);
    assert_eq!(v.after.player.hp, 0);
    assert!(v.after.opponent.hp > 0);
    assert!(v.after.opponent.hp < v.before.opponent.hp);
    assert_eq!(v.after.outcome, Outcome::Lost);
    assert_eq!(t.view(side.other()).after.outcome, Outcome::Won);
    v.messages.assert_absent("TiedAgainstText");
    synced(&t);
    finish(&mut b, side, LOSS, WIN)
}
both_sides!(explosion_loses_if_the_target_survives, survives(EXPLOSION));
both_sides!(
    selfdestruct_loses_if_the_target_survives,
    survives(SELFDESTRUCT)
);
both_sides!(
    double_edge_loses_if_the_target_survives,
    survives(DOUBLE_EDGE)
);
