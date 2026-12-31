use super::*;
use cse_test_suite::Item as Kind;

fn name(kind: Kind, text: &str, via_var: bool) -> Result<()> {
    let mut b = machine()?;
    Item.allocate(&mut b, 0x1200, 20)?;
    let index = item_index(kind);
    let id = Item.id(&mut b, index)?;
    if via_var {
        b.set("wScriptVar", id)?;
        Item.allocate(&mut b, 0x1300, Item.recent())?;
        collect(&mut b)?;
        assert_eq!(Item.entry(&b, id)?, index);
    }
    let operand = if via_var { 0 } else { index };
    let mut tiles: Vec<_> = text
        .bytes()
        .map(|ch| match ch {
            b'A'..=b'Z' => 0x80 + (ch - b'A'),
            b' ' => 0x7f,
            _ => panic!("unexpected letter"),
        })
        .collect();
    tiles.push(0x50);
    for buffer in 0..3 {
        for n in 3..=5 {
            b.write(&format!("wStringBuffer{n}"), &[0; 19])?;
        }
        with_byte(&mut b, "Script_getitemname", operand, buffer)?;
        assert_eq!(b.byte("wNamedObjectIndex")?, id);
        for n in 3..=5 {
            let result = b.read::<19>(&format!("wStringBuffer{n}"))?;
            if n == buffer + 3 {
                assert_eq!(
                    &result[..tiles.len()],
                    tiles.as_slice(),
                    "{text} in buffer {n}"
                );
            } else {
                assert_eq!(result, [0; 19]);
            }
        }
    }
    Ok(())
}

macro_rules! names {
    ($($name:ident: $kind:ident, $text:literal);+ $(;)?) => {$(
        mod $name {
            use super::*;

            #[test]
            fn literal_index() -> Result<()> {
                name(item::$kind, $text, false)
            }

            #[test]
            fn script_variable_after_collection() -> Result<()> {
                name(item::$kind, $text, true)
            }
        }
    )+};
}

names! {
    potion: POTION, "POTION";
    sacred_ash: SACRED_ASH, "SACRED ASH";
    bicycle: BICYCLE, "BICYCLE";
    old_rod: OLD_ROD, "OLD ROD";
    blue_card: BLUE_CARD, "BLUE CARD";
    rainbow_wing: RAINBOW_WING, "RAINBOW WING";
    master_ball: MASTER_BALL, "MASTER BALL";
    great_ball: GREAT_BALL, "GREAT BALL";
    park_ball: PARK_BALL, "PARK BALL";
    red_apricorn: RED_APRICORN, "RED APRICORN";
    mysteryberry: MYSTERYBERRY, "MYSTERYBERRY";
    berry: BERRY, "BERRY";
    gold_berry: GOLD_BERRY, "GOLD BERRY";
}
gen3_only! {
    names! {
        dive_ball: DIVE_BALL, "DIVE BALL";
        premier_ball: PREMIER_BALL, "PREMIER BALL";
    }
}
