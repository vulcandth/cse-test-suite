//! Field item tests start with an out-of-battle party and a real Bag stack.
use super::{Menu, quantity, use_item};
use crate::{Emulator, Item, Side, item};
use anyhow::{Context, Result, bail, ensure};

impl Emulator {
    /// Read the party menu's ABLE and NOT ABLE labels. Eggs leave a blank row.
    pub fn stone_labels(&mut self, stone: Item) -> Result<Vec<Option<bool>>> {
        self.select_stone(stone)?;
        let count = usize::from(self.byte("wPartyCount")?);
        ensure!((1..=6).contains(&count), "invalid party size {count}");
        self.write("wTilemap", &[0x7f; 20 * 18])?;
        self.call("PlacePartyMonEvoStoneCompatibility")?;
        let tiles = self.read::<360>("wTilemap")?;
        let mut labels = Vec::new();
        for row in 1..=count {
            let x = row * 40 + 12;
            labels.push(match &tiles[x..x + 8] {
                [0x80, 0x81, 0x8b, 0x84, 0x7f, 0x7f, 0x7f, 0x7f] => Some(true),
                [0x8d, 0x8e, 0x93, 0x7f, 0x80, 0x81, 0x8b, 0x84] => Some(false),
                [0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f] => None,
                bytes => bail!("unexpected stone label in slot {row}: {bytes:02x?}"),
            });
        }
        Ok(labels)
    }

    fn select_stone(&mut self, stone: Item) -> Result<()> {
        ensure!(
            matches!(
                stone,
                item::MOON_STONE
                    | item::FIRE_STONE
                    | item::THUNDERSTONE
                    | item::WATER_STONE
                    | item::LEAF_STONE
                    | item::SUN_STONE
            ),
            "{stone:?} is not an evolution stone"
        );
        self.set("wBattleMode", 0)?;
        self.set("wBattleType", 0)?;
        // Like the scrolling menu, resolve the Bag index on each use.
        // Collection can invalidate the ID allocated while adding the stack.
        let key = stone
            .index(self.gen3)
            .context("unavailable evolution stone")?;
        let id = self.allocate("Item", key)?;
        super::select_stack(self, stone, id)
    }

    /// Select a member for the game's item effect and accept the evolution.
    /// The caller can inspect the resulting party, Pokédex and remaining stock.
    pub fn use_stone(&mut self, stone: Item, slot: u8) -> Result<bool> {
        self.party_member(Side::Player, slot)?;
        self.select_stone(stone)?;
        let mut menu = Menu {
            selection: Some(use_item(stone).on(slot)),
            ..Menu::default()
        };
        crate::turn::stone_effect(self, &mut menu)?;
        ensure!(menu.selected, "the item did not open the party menu");
        Ok(self.byte("wItemEffectSucceeded")? != 0)
    }

    /// Count the item across all stacks in the fixture's Bag.
    pub fn bag_quantity(&self, item: Item) -> Result<u16> {
        quantity(self, item)
    }
}
