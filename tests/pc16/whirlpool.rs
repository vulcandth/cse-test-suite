//! Check the Johto obstacle that still requires Whirlpool on Gen3.
//! Stop when the game queues the confirmation or rejection script.
use crate::support::prelude::*;
use cse_test_suite::{Emulator, Rom};

const GLACIER: u8 = 1 << 6;
const BLOCK: usize = 44;

fn facing(team: impl Into<Team>) -> Result<Emulator> {
    let mut b = Battle::builder(team, mon(MEW, [SPLASH])).roster()?;
    // Face down from (6, 5). With a four-block map and its border the
    // facing block starts at 1 + (3 + 1) * (4 + 6) + 3.
    b.set("wMapTileset", 1)?;
    b.set("wMapWidth", 4)?;
    b.set("wPlayerDirection", 0)?;
    b.set("wPlayerMapX", 6)?;
    b.set("wPlayerMapY", 5)?;
    b.set("wTileDown", 0x24)?;
    b.set("wJohtoBadges", GLACIER)?;
    let mut blocks = [0; BLOCK + 1];
    blocks[BLOCK] = 7;
    b.write("wOverworldMapBlocks", &blocks)?;
    Ok(b)
}

fn check(b: &mut Emulator, slot: Option<u8>) -> Result<()> {
    let rom = Rom::configured(crate::PROFILE)?;
    let script = rom.symbol(if slot.is_some() {
        "Script_AskWhirlpoolOW"
    } else {
        "Script_MightyWhirlpool"
    })?;
    let before = b.read::<{ BLOCK + 1 }>("wOverworldMapBlocks")?;
    assert_ne!(b.call("TryWhirlpoolOW")?.f & 0x10, 0);
    assert_eq!(u16::from(b.byte("wScriptBank")?), script.bank);
    assert_eq!(u16::from_le_bytes(b.read("wScriptPos")?), script.address);
    assert_eq!(b.read("wOverworldMapBlocks")?, before);
    if let Some(n) = slot {
        assert_eq!(b.byte("wCurPartyMon")?, n - 1);
        assert_eq!(
            u16::from_le_bytes(b.read("wCutWhirlpoolOverworldBlockAddr")?),
            rom.symbol("wOverworldMapBlocks")?.address + BLOCK as u16
        );
        assert_eq!(b.byte("wCutWhirlpoolReplacementBlock")?, 0x36);
        assert_eq!(b.byte("wCutWhirlpoolAnimationType")?, 0);
    }
    Ok(())
}

fn user() -> Mon {
    mon(GYARADOS, [WHIRLPOOL])
}
fn other() -> Mon {
    mon(MEW, [SURF, ROCK_SMASH, WATERFALL, STRENGTH])
}

#[test]
fn whirlpool_in_the_lead() -> Result<()> {
    check(&mut facing(user())?, Some(1))
}

#[test]
fn whirlpool_in_the_last_move_of_the_last_member() -> Result<()> {
    let last = mon(GYARADOS, [BITE, SURF, WATERFALL, WHIRLPOOL]);
    let mut b = facing([other(), other(), other(), other(), other(), last])?;
    check(&mut b, Some(6))
}

#[test]
fn the_first_eligible_member_gets_the_prompt() -> Result<()> {
    check(&mut facing([other(), user(), user()])?, Some(2))
}

#[test]
fn an_egg_cannot_use_whirlpool() -> Result<()> {
    check(&mut facing([other(), egg(SQUIRTLE, [WHIRLPOOL])])?, None)
}

#[test]
fn skip_the_egg_and_find_the_next_user() -> Result<()> {
    check(
        &mut facing([other(), egg(SQUIRTLE, [WHIRLPOOL]), user()])?,
        Some(3),
    )
}

#[test]
fn no_pp_is_needed_for_a_field_move() -> Result<()> {
    check(&mut facing(user().pp(WHIRLPOOL, 0))?, Some(1))
}

#[test]
fn a_fainted_member_can_use_a_field_move() -> Result<()> {
    check(&mut facing([other(), user().hp(0)])?, Some(2))
}

#[test]
fn rock_smash_and_surf_cannot_clear_a_whirlpool() -> Result<()> {
    check(&mut facing(other())?, None)
}

gen3_only! {
    #[test]
    fn dive_cannot_clear_a_whirlpool() -> Result<()> {
        check(&mut facing(mon(MEW, [DIVE]))?, None)
    }
}

#[test]
fn every_other_badge_leaves_the_way_blocked() -> Result<()> {
    let mut b = facing(user())?;
    b.set("wJohtoBadges", !GLACIER)?;
    check(&mut b, None)
}

#[test]
fn a_different_tileset_with_the_same_block_is_not_a_whirlpool() -> Result<()> {
    let mut b = facing(user())?;
    b.set("wMapTileset", 2)?;
    check(&mut b, None)
}

#[test]
fn the_facing_tile_must_have_whirlpool_collision() -> Result<()> {
    let mut b = facing(user())?;
    b.set("wTileDown", 0x29)?;
    check(&mut b, None)
}

#[test]
fn the_collision_alone_cannot_supply_the_replacement() -> Result<()> {
    let mut b = facing(user())?;
    b.write("wOverworldMapBlocks", &[0x36; BLOCK + 1])?;
    check(&mut b, None)
}

mod ids {
    use super::*;
    use crate::pc16::{Table, collect};

    fn fill(b: &mut Emulator) -> Result<()> {
        let t = Table::Move;
        t.allocate(b, 0x600, t.capacity() - t.used(b)?)?;
        assert_eq!(t.used(b)?, t.capacity());
        Ok(())
    }

    #[test]
    fn loaded_whirlpool_survives_collection() -> Result<()> {
        let mut b = facing([other(), user()])?;
        fill(&mut b)?;
        collect(&mut b)?;
        check(&mut b, Some(2))
    }

    #[test]
    fn searching_a_full_table_for_an_absent_move() -> Result<()> {
        let mut b = facing(other())?;
        let before = b.party_member(Player, 1)?;
        fill(&mut b)?;
        check(&mut b, None)?;
        assert_eq!(b.party_member(Player, 1)?, before);
        Ok(())
    }
}
