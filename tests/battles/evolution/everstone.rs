use super::*;

// The immediately adjacent items in CSE's index are Big Pearl and Spell Tag.
// Neither should be mistaken for an Everstone in a 16-bit comparison.
fn compare(from: Species, level: u8, item: Item, target: Species) -> Result<()> {
    level_up(
        candidate(from, level).happiness(218).item(item),
        TimeOfDay::Day,
        target,
    )
}

#[test]
fn bulbasaur_with_big_pearl() -> Result<()> {
    compare(BULBASAUR, 16, item::BIG_PEARL, IVYSAUR)
}

#[test]
fn bulbasaur_with_everstone() -> Result<()> {
    compare(BULBASAUR, 16, item::EVERSTONE, BULBASAUR)
}

#[test]
fn bulbasaur_with_spell_tag() -> Result<()> {
    compare(BULBASAUR, 16, item::SPELL_TAG, IVYSAUR)
}

#[test]
fn bulbasaur_with_leftovers() -> Result<()> {
    compare(BULBASAUR, 16, item::LEFTOVERS, IVYSAUR)
}

#[test]
fn bulbasaur_with_berry() -> Result<()> {
    compare(BULBASAUR, 16, item::BERRY, IVYSAUR)
}

#[test]
fn bulbasaur_with_no_item() -> Result<()> {
    compare(BULBASAUR, 16, item::NO_ITEM, IVYSAUR)
}

#[test]
fn tyrogue_with_big_pearl() -> Result<()> {
    compare(TYROGUE, 20, item::BIG_PEARL, HITMONTOP)
}

#[test]
fn tyrogue_with_everstone() -> Result<()> {
    compare(TYROGUE, 20, item::EVERSTONE, TYROGUE)
}

#[test]
fn tyrogue_with_spell_tag() -> Result<()> {
    compare(TYROGUE, 20, item::SPELL_TAG, HITMONTOP)
}

#[test]
fn tyrogue_with_leftovers() -> Result<()> {
    compare(TYROGUE, 20, item::LEFTOVERS, HITMONTOP)
}

#[test]
fn tyrogue_with_berry() -> Result<()> {
    compare(TYROGUE, 20, item::BERRY, HITMONTOP)
}

#[test]
fn tyrogue_with_no_item() -> Result<()> {
    compare(TYROGUE, 20, item::NO_ITEM, HITMONTOP)
}

#[test]
fn pichu_with_big_pearl() -> Result<()> {
    compare(PICHU, 31, item::BIG_PEARL, PIKACHU)
}

#[test]
fn pichu_with_everstone() -> Result<()> {
    compare(PICHU, 31, item::EVERSTONE, PICHU)
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn pichu_with_spell_tag() -> Result<()> {
        compare(PICHU, 31, item::SPELL_TAG, PIKACHU)
    }
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn pichu_with_leftovers() -> Result<()> {
        compare(PICHU, 31, item::LEFTOVERS, PIKACHU)
    }
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn pichu_with_berry() -> Result<()> {
        compare(PICHU, 31, item::BERRY, PIKACHU)
    }
}

#[test]
fn pichu_with_no_item() -> Result<()> {
    compare(PICHU, 31, item::NO_ITEM, PIKACHU)
}

#[test]
fn eevee_with_big_pearl() -> Result<()> {
    compare(EEVEE, 31, item::BIG_PEARL, ESPEON)
}

#[test]
fn eevee_with_everstone() -> Result<()> {
    compare(EEVEE, 31, item::EVERSTONE, EEVEE)
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn eevee_with_spell_tag() -> Result<()> {
        compare(EEVEE, 31, item::SPELL_TAG, ESPEON)
    }
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn eevee_with_leftovers() -> Result<()> {
        compare(EEVEE, 31, item::LEFTOVERS, ESPEON)
    }
}

gen3_regression! {
    "A higher item index blocks friendship evolution. See docs/regressions.md.",
    #[test]
    fn eevee_with_berry() -> Result<()> {
        compare(EEVEE, 31, item::BERRY, ESPEON)
    }
}

#[test]
fn eevee_with_no_item() -> Result<()> {
    compare(EEVEE, 31, item::NO_ITEM, ESPEON)
}
