use super::*;
use crate::support::sides::held;
use item::{BERRY, GOLD_BERRY, NO_ITEM};

fn drum(
    side: Side,
    species: Species,
    hp: u16,
    stage: i8,
    item: Item,
    expected_hp: u16,
    expected_stage: i8,
) -> Result<()> {
    let mut b = builder(
        side,
        mon(species, [BELLY_DRUM]).hp(hp).item(item),
        mon(SNORLAX, [SPLASH]).level(10),
    )
    .stage(side, Attack, stage)
    .start()?;
    let t = play(&mut b, side, BELLY_DRUM, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.before.active(side).stage(Attack), stage);
    let a = t.after.active(side);
    assert_eq!(a.stage(Attack), expected_stage);
    assert_eq!(a.hp, expected_hp);
    assert_eq!(t.before.active(side).pp(BELLY_DRUM), a.pp(BELLY_DRUM) + 1);
    assert_eq!(t.messages.contains("BellyDrumText"), expected_stage > stage);
    assert!(t.hits.is_empty());
    held(
        &b,
        side,
        if a.hp > t.after_first.active(side).hp {
            NO_ITEM
        } else {
            item
        },
    )
}
both_sides!(from_minus_6, drum(MEW, 175, -6, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_6, drum(MEW, 87, -6, NO_ITEM, 87, -6));
both_sides!(from_minus_5, drum(MEW, 175, -5, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_5, drum(MEW, 87, -5, NO_ITEM, 87, -5));
both_sides!(from_minus_4, drum(MEW, 175, -4, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_4, drum(MEW, 87, -4, NO_ITEM, 87, -4));
both_sides!(from_minus_3, drum(MEW, 175, -3, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_3, drum(MEW, 87, -3, NO_ITEM, 87, -3));
both_sides!(from_minus_2, drum(MEW, 175, -2, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_2, drum(MEW, 87, -2, NO_ITEM, 87, -2));
both_sides!(from_minus_1, drum(MEW, 175, -1, NO_ITEM, 88, 6));
both_sides!(low_hp_from_minus_1, drum(MEW, 87, -1, NO_ITEM, 87, -1));
both_sides!(from_neutral, drum(MEW, 175, 0, NO_ITEM, 88, 6));
both_sides!(low_hp_from_neutral, drum(MEW, 87, 0, NO_ITEM, 87, 0));
both_sides!(from_plus_1, drum(MEW, 175, 1, NO_ITEM, 88, 6));
both_sides!(low_hp_from_plus_1, drum(MEW, 87, 1, NO_ITEM, 87, 1));
both_sides!(from_plus_2, drum(MEW, 175, 2, NO_ITEM, 88, 6));
both_sides!(low_hp_from_plus_2, drum(MEW, 87, 2, NO_ITEM, 87, 2));
both_sides!(from_plus_3, drum(MEW, 175, 3, NO_ITEM, 88, 6));
both_sides!(low_hp_from_plus_3, drum(MEW, 87, 3, NO_ITEM, 87, 3));
both_sides!(from_plus_4, drum(MEW, 175, 4, NO_ITEM, 88, 6));
both_sides!(low_hp_from_plus_4, drum(MEW, 87, 4, NO_ITEM, 87, 4));
both_sides!(from_plus_5, drum(MEW, 175, 5, NO_ITEM, 88, 6));
both_sides!(low_hp_from_plus_5, drum(MEW, 87, 5, NO_ITEM, 87, 5));
both_sides!(from_plus_6, drum(MEW, 175, 6, NO_ITEM, 175, 6));
both_sides!(low_hp_from_plus_6, drum(MEW, 87, 6, NO_ITEM, 87, 6));
both_sides!(mew_at_1_hp, drum(MEW, 1, 0, NO_ITEM, 1, 0));
both_sides!(mew_at_86_hp, drum(MEW, 86, 0, NO_ITEM, 86, 0));
both_sides!(mew_at_87_hp, drum(MEW, 87, 0, NO_ITEM, 87, 0));
both_sides!(mew_at_88_hp, drum(MEW, 88, 0, NO_ITEM, 1, 6));
both_sides!(mew_at_174_hp, drum(MEW, 174, 0, NO_ITEM, 87, 6));
both_sides!(feraligatr_at_1_hp, drum(FERALIGATR, 1, 0, NO_ITEM, 1, 0));
both_sides!(feraligatr_at_79_hp, drum(FERALIGATR, 79, 0, NO_ITEM, 79, 0));
both_sides!(feraligatr_at_80_hp, drum(FERALIGATR, 80, 0, NO_ITEM, 80, 0));
both_sides!(feraligatr_at_81_hp, drum(FERALIGATR, 81, 0, NO_ITEM, 1, 6));
both_sides!(
    feraligatr_at_159_hp,
    drum(FERALIGATR, 159, 0, NO_ITEM, 79, 6)
);
both_sides!(chansey_at_1_hp, drum(CHANSEY, 1, 0, NO_ITEM, 1, 0));
both_sides!(chansey_at_161_hp, drum(CHANSEY, 161, 0, NO_ITEM, 161, 0));
both_sides!(chansey_at_162_hp, drum(CHANSEY, 162, 0, NO_ITEM, 162, 0));
both_sides!(chansey_at_163_hp, drum(CHANSEY, 163, 0, NO_ITEM, 1, 6));
both_sides!(chansey_at_324_hp, drum(CHANSEY, 324, 0, NO_ITEM, 162, 6));
both_sides!(berry_at_88_hp, drum(MEW, 88, 0, BERRY, 11, 6));
both_sides!(berry_at_174_hp, drum(MEW, 174, 0, BERRY, 97, 6));
both_sides!(berry_at_175_hp, drum(MEW, 175, 0, BERRY, 88, 6));
both_sides!(gold_berry_at_88_hp, drum(MEW, 88, 0, GOLD_BERRY, 31, 6));
both_sides!(gold_berry_at_174_hp, drum(MEW, 174, 0, GOLD_BERRY, 117, 6));
both_sides!(gold_berry_at_175_hp, drum(MEW, 175, 0, GOLD_BERRY, 88, 6));
