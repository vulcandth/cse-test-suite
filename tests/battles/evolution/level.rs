use super::*;

fn boundary(from: Species, level: u8, to: Species, held: Item) -> Result<()> {
    level_up(candidate(from, level).item(held), TimeOfDay::Morning, to)
}

// Each row is a reference entry, independent of the loaded game.
// See docs/evolution-sources.md for the article and revision per species.
macro_rules! levels {
    ($($name:ident, $from:ident, $level:literal, $to:ident;)+) => {
        $(
            mod $name {
                use super::*;

                #[test]
                fn one_level_early() -> Result<()> {
                    boundary($from, $level - 1, $from, item::NO_ITEM)
                }

                #[test]
                fn at_the_threshold() -> Result<()> {
                    boundary($from, $level, $to, item::NO_ITEM)
                }

                #[test]
                fn one_level_late() -> Result<()> {
                    boundary($from, $level + 1, $to, item::NO_ITEM)
                }

                #[test]
                fn with_everstone() -> Result<()> {
                    boundary($from, $level, $from, item::EVERSTONE)
                }
            }
        )+
    };
}

mod johto;
mod kanto;
gen3_only! {
    mod hoenn;
}
