//! Let a real knockout present the four-move replacement menu.
use super::*;
use cse_test_suite::Emulator;
use vibe_emu_core::debug::Register::AF;

fn forget(movement: Move, protected: bool, slot: usize) -> Result<()> {
    // The harness requires an exact input queue. Ask the game's menu
    // predicate whether it will prompt twice so we can back out on retry.
    // The protected moves below set the expected result independently.
    let mut menu = Emulator::new(crate::PROFILE, Player)?;
    menu.load_move(movement.id())?;
    let id = menu.byte("wPlayerMoveStructAnimation")?;
    let retry = menu.call_with("IsHMMove", &[(AF, u16::from(id) << 8)])?.f & 0x10 != 0;

    let mut moves = [QUICK_ATTACK, TACKLE, GROWL, SPLASH];
    moves[slot] = movement;
    let mut b = trainer(
        mon(SQUIRTLE, moves)
            .level(6)
            .xp_to_next(1)
            .pp(movement, 2)
            .pp_ups(movement, 1),
    )?;
    b.replace_move(movement, BUBBLE);
    if retry {
        b.decline_move(BUBBLE);
    }
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    let member = b.party(Player, 1)?;
    let message = t.messages.contains("MoveCantForgetHMText");
    assert_eq!(member.level, 7);
    assert_eq!(member.moves, t.after.player.moves);
    if !protected {
        moves[slot] = BUBBLE;
    }
    assert_eq!((message, member.moves[slot]), (protected, moves[slot]));
    assert_eq!(member.moves, moves);
    if protected {
        assert!(t.learned_moves.is_empty());
        assert_eq!(member.pp(movement), 2);
        assert_eq!(member.pp_ups(movement), 1);
    } else {
        assert_eq!(t.learned_moves, [(1, BUBBLE)]);
        assert_eq!(member.pp(BUBBLE), 30);
        assert_eq!(member.pp_ups(BUBBLE), 0);
    }
    Ok(())
}

macro_rules! movement {
    ($name:ident, $movement:ident, $hm:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn second_slot() -> Result<()> {
                forget($movement, $hm, 1)
            }

            #[test]
            fn fourth_slot() -> Result<()> {
                forget($movement, $hm, 3)
            }
        }
    };
}

movement!(cut, CUT, true);
movement!(fly, FLY, true);
movement!(surf, SURF, true);
movement!(strength, STRENGTH, true);
movement!(flash, FLASH, true);
movement!(waterfall, WATERFALL, true);
// Johto maps still require Whirlpool on both branches.
movement!(whirlpool, WHIRLPOOL, true);
movement!(headbutt, HEADBUTT, false);
movement!(teleport, TELEPORT, false);
movement!(dig, DIG, false);
core_only! {
    movement!(rock_smash, ROCK_SMASH, false);
}
gen3_only! {
    movement!(rock_smash, ROCK_SMASH, true);
    movement!(dive, DIVE, true);
}

// Walk backwards so high-index moves get low temporary IDs first. This
// exceeds one conversion table and revisits earlier IDs after collection.
#[test]
fn protected_moves_across_the_entire_move_list() -> Result<()> {
    let mut b = Emulator::new(crate::PROFILE, Player)?;
    let last = if crate::GEN == 2 {
        BEAT_UP
    } else {
        PSYCHO_BOOST
    };
    for index in (1..=last.id()).rev() {
        let movement = Move::from_id(index).expect("missing move index");
        let protected = matches!(
            movement,
            CUT | FLY | SURF | STRENGTH | FLASH | WATERFALL | WHIRLPOOL
        ) || (crate::GEN == 3 && matches!(movement, ROCK_SMASH | DIVE));
        b.load_move(index)?;
        let id = b.byte("wPlayerMoveStructAnimation")?;
        let cpu = b.call_with("IsHMMove", &[(AF, u16::from(id) << 8)])?;
        assert_eq!(cpu.f & 0x10 != 0, protected, "{movement:?}, ID {id}");
    }
    Ok(())
}
