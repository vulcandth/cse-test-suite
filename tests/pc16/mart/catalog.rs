//! Fixed expectations from the English Crystal shop lists and base prices.
use super::*;

macro_rules! shops {
    ($($name:ident $id:literal => [$($it:ident $price:literal),+ $(,)?]);+ $(;)?) => {
        pub(super) fn entries(shop: u8) -> &'static [(Item, u32)] {
            match shop {
                $($id => &[$(($it, $price)),+],)+
                _ => unreachable!("unknown shop {shop}"),
            }
        }
        $(
            #[test]
            fn $name() -> Result<()> {
                let mut b = machine()?;
                load(&mut b, $id)?;
                stock(&b, entries($id))
            }
        )+
    };
}

shops! {
    cherrygrove 0 => [
        POTION 300, ANTIDOTE 100, PARLYZ_HEAL 200, AWAKENING 250,
    ];
    cherrygrove_dex 1 => [
        POKE_BALL 200, POTION 300, ANTIDOTE 100, PARLYZ_HEAL 200,
        AWAKENING 250,
    ];
    violet 2 => [
        POKE_BALL 200, POTION 300, ESCAPE_ROPE 550, ANTIDOTE 100,
        PARLYZ_HEAL 200, AWAKENING 250, X_DEFEND 550, X_ATTACK 500,
        X_SPEED 350, FLOWER_MAIL 50,
    ];
    azalea 3 => [
        CHARCOAL 9800, POKE_BALL 200, POTION 300, SUPER_POTION 700,
        ESCAPE_ROPE 550, REPEL 350, ANTIDOTE 100, PARLYZ_HEAL 200,
        FLOWER_MAIL 50,
    ];
    cianwood 4 => [
        POTION 300, SUPER_POTION 700, HYPER_POTION 1200, FULL_HEAL 600,
        REVIVE 1500,
    ];
    goldenrod_2f_1 5 => [
        POTION 300, SUPER_POTION 700, ANTIDOTE 100, PARLYZ_HEAL 200,
        AWAKENING 250, BURN_HEAL 250, ICE_HEAL 250,
    ];
    goldenrod_2f_2 6 => [
        POKE_BALL 200, GREAT_BALL 600, ESCAPE_ROPE 550, REPEL 350,
        REVIVE 1500, FULL_HEAL 600, POKE_DOLL 1000, FLOWER_MAIL 50,
    ];
    goldenrod_3f 7 => [
        X_SPEED 350, X_SPECIAL 350, X_DEFEND 550, X_ATTACK 500,
        DIRE_HIT 650, GUARD_SPEC 700, X_ACCURACY 950,
    ];
    goldenrod_4f 8 => [
        PROTEIN 9800, IRON 9800, CARBOS 9800, CALCIUM 9800,
        HP_UP 9800,
    ];
    olivine 13 => [
        GREAT_BALL 600, SUPER_POTION 700, HYPER_POTION 1200, ANTIDOTE 100,
        PARLYZ_HEAL 200, AWAKENING 250, ICE_HEAL 250, SUPER_REPEL 500,
        SURF_MAIL 50,
    ];
    ecruteak 14 => [
        POKE_BALL 200, GREAT_BALL 600, POTION 300, SUPER_POTION 700,
        ANTIDOTE 100, PARLYZ_HEAL 200, AWAKENING 250, BURN_HEAL 250,
        ICE_HEAL 250, REVIVE 1500,
    ];
    mahogany_before 15 => [
        TINYMUSHROOM 500, SLOWPOKETAIL 9800, POKE_BALL 200, POTION 300,
    ];
    mahogany_after 16 => [
        RAGECANDYBAR 300, GREAT_BALL 600, SUPER_POTION 700, HYPER_POTION 1200,
        ANTIDOTE 100, PARLYZ_HEAL 200, SUPER_REPEL 500, REVIVE 1500,
        FLOWER_MAIL 50,
    ];
    blackthorn 17 => [
        GREAT_BALL 600, ULTRA_BALL 1200, HYPER_POTION 1200, MAX_POTION 2500,
        FULL_HEAL 600, REVIVE 1500, MAX_REPEL 700, X_DEFEND 550,
        X_ATTACK 500,
    ];
    viridian 18 => [
        ULTRA_BALL 1200, HYPER_POTION 1200, FULL_HEAL 600, REVIVE 1500,
        ANTIDOTE 100, PARLYZ_HEAL 200, AWAKENING 250, BURN_HEAL 250,
        FLOWER_MAIL 50,
    ];
    pewter 19 => [
        GREAT_BALL 600, SUPER_POTION 700, SUPER_REPEL 500, ANTIDOTE 100,
        PARLYZ_HEAL 200, AWAKENING 250, BURN_HEAL 250,
    ];
    cerulean 20 => [
        GREAT_BALL 600, ULTRA_BALL 1200, SUPER_POTION 700, SUPER_REPEL 500,
        FULL_HEAL 600, X_DEFEND 550, X_ATTACK 500, DIRE_HIT 650,
        SURF_MAIL 50,
    ];
    lavender 21 => [
        GREAT_BALL 600, POTION 300, SUPER_POTION 700, MAX_REPEL 700,
        ANTIDOTE 100, PARLYZ_HEAL 200, AWAKENING 250, BURN_HEAL 250,
    ];
    vermilion 22 => [
        ULTRA_BALL 1200, SUPER_POTION 700, HYPER_POTION 1200, REVIVE 1500,
        PARLYZ_HEAL 200, AWAKENING 250, BURN_HEAL 250, LITEBLUEMAIL 50,
    ];
    celadon_2f_1 23 => [
        POTION 300, SUPER_POTION 700, HYPER_POTION 1200, MAX_POTION 2500,
        REVIVE 1500, SUPER_REPEL 500, MAX_REPEL 700,
    ];
    celadon_2f_2 24 => [
        POKE_BALL 200, GREAT_BALL 600, ULTRA_BALL 1200, ESCAPE_ROPE 550,
        FULL_HEAL 600, ANTIDOTE 100, BURN_HEAL 250, ICE_HEAL 250,
        AWAKENING 250, PARLYZ_HEAL 200,
    ];
    celadon_4f 26 => [
        POKE_DOLL 1000, LOVELY_MAIL 50, SURF_MAIL 50,
    ];
    celadon_5f_1 27 => [
        HP_UP 9800, PROTEIN 9800, IRON 9800, CARBOS 9800,
        CALCIUM 9800,
    ];
    celadon_5f_2 28 => [
        X_ACCURACY 950, GUARD_SPEC 700, DIRE_HIT 650, X_ATTACK 500,
        X_DEFEND 550, X_SPEED 350, X_SPECIAL 350,
    ];
    fuchsia 29 => [
        GREAT_BALL 600, ULTRA_BALL 1200, SUPER_POTION 700, HYPER_POTION 1200,
        FULL_HEAL 600, MAX_REPEL 700, FLOWER_MAIL 50,
    ];
    saffron 30 => [
        GREAT_BALL 600, ULTRA_BALL 1200, HYPER_POTION 1200, MAX_POTION 2500,
        FULL_HEAL 600, X_ATTACK 500, X_DEFEND 550, FLOWER_MAIL 50,
    ];
    mt_moon 31 => [
        POKE_DOLL 1000, FRESH_WATER 200, SODA_POP 300, LEMONADE 350,
        REPEL 350, PORTRAITMAIL 50,
    ];
    indigo_plateau 32 => [
        ULTRA_BALL 1200, MAX_REPEL 700, HYPER_POTION 1200, MAX_POTION 2500,
        FULL_RESTORE 3000, REVIVE 1500, FULL_HEAL 600,
    ];
    underground 33 => [
        ENERGYPOWDER 500, ENERGY_ROOT 800, HEAL_POWDER 450, REVIVAL_HERB 2800,
    ];
    unlisted_mart 255 => [
        POKE_BALL 200, POTION 300,
    ];
}

// Both branches sell the same TM numbers. The taught moves differ.
fn machines(shop: u8, expected: &[(u8, u32)]) -> Result<()> {
    let mut b = machine()?;
    load(&mut b, shop)?;
    let ids = items(&b, expected.len())?;
    for (i, id) in ids.into_iter().enumerate() {
        let (number, cost) = expected[i];
        b.set("wNamedObjectIndex", id)?;
        b.call("GetItemName")?;
        let name = [0x93, 0x8c, 0xf6 + number / 10, 0xf6 + number % 10, 0x50];
        assert_eq!(b.read::<5>("wStringBuffer1")?, name, "TM{number:02}");
        assert_eq!(price(&b, i)?, cost, "TM{number:02}");
    }
    Ok(())
}

#[test]
fn goldenrod_5f() -> Result<()> {
    machines(9, &[(41, 3000), (48, 3000), (33, 3000)])
}

#[test]
fn goldenrod_5f_with_tm02() -> Result<()> {
    machines(10, &[(41, 3000), (48, 3000), (33, 3000), (2, 2000)])
}

#[test]
fn goldenrod_5f_with_tm08() -> Result<()> {
    machines(11, &[(41, 3000), (48, 3000), (33, 3000), (8, 1000)])
}

#[test]
fn goldenrod_5f_with_both_extra_tms() -> Result<()> {
    machines(
        12,
        &[(41, 3000), (48, 3000), (33, 3000), (2, 2000), (8, 1000)],
    )
}

#[test]
fn celadon_3f() -> Result<()> {
    machines(
        25,
        &[(10, 3000), (11, 2000), (17, 3000), (18, 2000), (37, 2000)],
    )
}
