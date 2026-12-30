//! docs/sources.md#type-chart. Rows and columns follow the Gen II–V chart.
//! Each pair is an independently selectable Cargo test.
use crate::PROFILE;
use cse_test_suite::*;

const TYPES: [u8; 17] = [0, 20, 21, 23, 22, 25, 1, 3, 4, 2, 24, 7, 5, 8, 26, 27, 9];
const NAMES: [&str; 17] = [
    "Normal", "Fire", "Water", "Electric", "Grass", "Ice", "Fighting", "Poison", "Ground",
    "Flying", "Psychic", "Bug", "Rock", "Ghost", "Dragon", "Dark", "Steel",
];

fn matchup(
    b: &mut Emulator,
    side: Side,
    attack: u8,
    target: [u8; 2],
    identified: bool,
) -> Result<u8> {
    b.set(&side.var("MoveStructType"), attack)?;
    b.write(&side.other().mon("Type1"), &target)?;
    b.set(&side.other().var("SubStatus1"), u8::from(identified) << 3)?;
    b.set("wTypeMatchup", 0xff)?;
    b.call("BattleCheckTypeMatchup")?;
    b.byte("wTypeMatchup")
}

fn single(attack: usize, defense: usize, expected: u8) -> Result<()> {
    let factor = match expected {
        b'.' => 10,
        b'w' => 20,
        b'r' => 5,
        b'0' => 0,
        _ => unreachable!(),
    };
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        assert_eq!(
            matchup(&mut b, side, TYPES[attack], [TYPES[defense]; 2], false)?,
            factor,
            "{PROFILE} {side:?} {} vs {}",
            NAMES[attack],
            NAMES[defense]
        );
    }
    Ok(())
}
macro_rules! defenders {
    ($($name:ident $index:literal;)*) => {$(
        #[test]
        fn $name()->Result<()> { single(ATTACK,$index,ROW[$index]) }
    )*}
}
macro_rules! chart {
    ($($name:ident $index:literal $row:literal;)*)=>{$(
        mod $name {
            use super::*;
            const ATTACK:usize=$index;
            const ROW:&[u8;17]=$row;
            defenders! {
                against_normal 0;
                against_fire 1;
                against_water 2;
                against_electric 3;
                against_grass 4;
                against_ice 5;
                against_fighting 6;
                against_poison 7;
                against_ground 8;
                against_flying 9;
                against_psychic 10;
                against_bug 11;
                against_rock 12;
                against_ghost 13;
                against_dragon 14;
                against_dark 15;
                against_steel 16;
            }
        }
    )*}
}

// Weak (w), resistant (r), neutral (.), immune (0).
chart! {
    normal   0 b"............r0..r";
    fire     1 b".rr.ww.....wr.r.w";
    water    2 b".wr.r...w...w.r..";
    electric 3 b"..wrr...0w....r..";
    grass    4 b".rw.r..rwr.rw.r.r";
    ice      5 b".rr.wr..ww....w.r";
    fighting 6 b"w....w.r.rrrw0.ww";
    poison   7 b"....w..rr...rr..0";
    ground   8 b".w.wr..w.0.rw...w";
    flying   9 b"...rw.w....wr...r";
    psychic 10 b"......ww..r....0r";
    bug     11 b".r..w.rr.rw..r.wr";
    rock    12 b".w...wr.rw.w....r";
    ghost   13 b"0.........w..w.rr";
    dragon  14 b"..............w.r";
    dark    15 b"......r...w..w.rr";
    steel   16 b".rrr.w......w...r";
}

#[test]
fn dual_types_stack_in_either_order() -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        for (attack, x, y, factor) in [
            (25, 4, 2, 40),   // Ice vs Ground/Flying
            (20, 22, 21, 10), // Fire vs Grass/Water
            (23, 21, 4, 0),   // Electric vs Water/Ground
            (20, 21, 26, 2),  // Fire vs Water/Dragon, 0.25 truncated in tenths
        ] {
            for target in [[x, y], [y, x]] {
                assert_eq!(
                    matchup(&mut b, side, attack, target, false)?,
                    factor,
                    "{side:?} {attack} vs {target:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn foresight_only_removes_normal_and_fighting_ghost_immunity() -> Result<()> {
    for side in SIDES {
        let mut b = Emulator::new(PROFILE, side)?;
        for (attack, target, after) in [
            (0, [8, 8], 10),
            (1, [8, 8], 10),
            (1, [8, 3], 5),
            (8, [0, 0], 0),
            (4, [2, 2], 0),
        ] {
            for (identified, expected) in [(false, 0), (true, after)] {
                assert_eq!(
                    matchup(&mut b, side, attack, target, identified)?,
                    expected,
                    "{side:?} {attack} vs {target:?} identified={identified}"
                );
            }
        }
    }
    Ok(())
}
