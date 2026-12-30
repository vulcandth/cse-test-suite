//! Translate only the fixture inputs for the optional replay against original
//! Crystal. Moves and species have the same numbers on Core. Held items do not.
use crate::Item;
use anyhow::{Context, Result, ensure};

pub(crate) struct Items(Vec<Option<u16>>);

impl Items {
    pub fn parse(source: &str) -> Result<Self> {
        let mut items = Vec::new();
        let names = Item::ALL
            .iter()
            .filter_map(|item| item.index(false).map(|id| (format!("{item:?}"), id)))
            .collect::<std::collections::HashMap<_, _>>();
        for line in source.lines() {
            let mut words = line
                .split(';')
                .next()
                .unwrap_or_default()
                .split_whitespace();
            match words.next() {
                Some("DEF") if words.next() == Some("NUM_ITEMS") => {
                    ensure!(items.first() == Some(&Some(0)), "missing NO_ITEM");
                    return Ok(Self(items));
                }
                Some("const") => {
                    let name = words.next().context("missing item name")?;
                    items.push(names.get(name).copied());
                }
                Some("const_def") if items.is_empty() && words.next().is_none() => (),
                Some(directive) if directive.starts_with("const_") => {
                    anyhow::bail!("unknown Crystal directive {directive}")
                }
                _ => (),
            }
        }
        anyhow::bail!("missing NUM_ITEMS")
    }

    pub fn index(&self, kind: &str, id: u8) -> Result<u16> {
        if kind != "Item" {
            return Ok(u16::from(id));
        }
        self.0
            .get(usize::from(id))
            .copied()
            .flatten()
            .with_context(|| format!("no matching Core item for Crystal ID {id}"))
    }

    pub fn id(&self, kind: &str, index: u16) -> Result<u8> {
        if kind != "Item" {
            return Ok(index.try_into()?);
        }
        let id = self
            .0
            .iter()
            .position(|&i| i == Some(index))
            .with_context(|| format!("no matching Crystal item for Core index {index}"))?;
        Ok(id.try_into()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_holes_keep_their_slot() -> Result<()> {
        let table = Items::parse(
            "const_def\nconst NO_ITEM\nconst UNUSED\nconst METAL_POWDER ; example\nDEF NUM_ITEMS EQU const_value - 1",
        )?;
        let powder = Item::METAL_POWDER.index(false).unwrap();
        assert_eq!(table.index("Item", 2)?, powder);
        assert_eq!(table.id("Item", powder)?, 2);
        assert!(table.index("Item", 1).is_err());
        assert!(
            table
                .id("Item", Item::SCOPE_LENS.index(false).unwrap())
                .is_err()
        );
        assert_eq!(table.id("Move", 2)?, 2);
        assert!(table.id("Move", 256).is_err());
        Ok(())
    }
}
