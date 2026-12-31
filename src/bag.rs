//! The game adds items to the Bag and applies each item effect.
mod stone;

use crate::{Action, Emulator, Item, Side, item};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::debug::Register;

/// Use an item from the Bag. The active member is the default target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct ItemUse {
    pub(crate) item: Item,
    slot: Option<u8>,
}

pub fn use_item(item: Item) -> ItemUse {
    ItemUse { item, slot: None }
}

impl ItemUse {
    /// Select a party member. The first slot is 1.
    pub fn on(mut self, slot: u8) -> Self {
        self.slot = Some(slot);
        self
    }

    pub(crate) fn validate(self, emu: &Emulator) -> Result<()> {
        ensure!(
            quantity(emu, self.item)? > 0,
            "no {:?} in the Bag",
            self.item
        );
        ensure!(
            emu.stock
                .iter()
                .any(|entry| entry.item == self.item && entry.context != 0),
            "{:?} has no Use command in battle",
            self.item
        );
        if let Some(slot) = self.slot {
            crate::state::party(emu, Side::Player, slot)?;
        }
        Ok(())
    }
}

impl From<ItemUse> for Action {
    fn from(selection: ItemUse) -> Self {
        Self::Item(selection)
    }
}

// The standard pocket stores both bytes of each CSE index. Balls and
// Gen3 berries each have a pocket with an implicit high byte.
#[derive(Clone, Copy)]
pub(crate) struct Entry {
    item: Item,
    id: u8,
    context: u8,
    pocket: &'static str,
    key: u16,
}

pub(crate) fn prepare(emu: &mut Emulator, bag: &[(Item, u8)]) -> Result<()> {
    for pocket in ["wNumItems", "wNumKeyItems", "wNumBalls"] {
        emu.write(pocket, &[0, 0xff])?;
    }
    if emu.gen3 {
        emu.write("wNumBerries", &[0, 0xff])?;
    }
    for &(item, count) in bag {
        ensure!(item != item::NO_ITEM, "NO_ITEM cannot go in the Bag");
        ensure!((1..=99).contains(&count), "item quantity must be 1..=99");
        let index = item
            .index(emu.gen3)
            .with_context(|| format!("{item:?} unavailable"))?;
        let id = emu.allocate("Item", index)?;
        emu.set("wCurItem", id)?;
        emu.call("CheckItemContext")?;
        let context = emu.byte("wItemAttributeValue")?;
        emu.call("CheckItemPocket")?;
        let (pocket, key) = match emu.byte("wItemAttributeValue")? {
            1 => ("wNumItems", index),
            3 => ("wNumBalls", index & 255),
            5 if emu.gen3 => ("wNumBerries", index & 255),
            _ => anyhow::bail!("{item:?} is outside the battle pockets"),
        };
        emu.set("wItemQuantityChange", count)?;
        emu.reg(Register::HL, emu.rom.symbol("wNumItems")?.address);
        let cpu = emu.call("ReceiveItem")?;
        ensure!(cpu.f & 0x10 != 0, "cannot put {count} {item:?} in the Bag");
        if !emu.stock.iter().any(|e| e.item == item) {
            emu.stock.push(Entry {
                item,
                id,
                pocket,
                key: if emu.rom.crystal.is_some() {
                    u16::from(id)
                } else {
                    key
                },
                context,
            });
        }
    }
    Ok(())
}

fn stacks(emu: &Emulator, item: Item) -> Result<Vec<(u8, u8)>> {
    let Some(&entry) = emu.stock.iter().find(|s| s.item == item) else {
        return Ok(Vec::new());
    };
    // Original Crystal stores an item ID and count in both pockets.
    let width = if entry.pocket == "wNumItems" && emu.rom.crystal.is_none() {
        3
    } else {
        2
    };
    let end = 1 + width * usize::from(emu.byte(entry.pocket)?);
    let (region, start) = emu.rom.symbol(entry.pocket)?.ram()?;
    let view = emu.gb.inspect();
    let data = view
        .region(region)
        .and_then(|ram| ram.get(start..=start + end))
        .context("Bag pocket extends past WRAM")?;
    ensure!(
        data.get(end) == Some(&0xff),
        "invalid Bag terminator in {}",
        entry.pocket
    );
    let mut found = Vec::new();
    for (i, slot) in data[1..end].chunks_exact(width).enumerate() {
        let id = if width == 3 {
            u16::from_be_bytes([slot[0], slot[1]])
        } else {
            u16::from(slot[0])
        };
        if id == entry.key {
            found.push((i as u8, slot[width - 1]));
        }
    }
    Ok(found)
}

pub(crate) fn quantity(emu: &Emulator, item: Item) -> Result<u16> {
    Ok(stacks(emu, item)?.iter().map(|&(_, n)| u16::from(n)).sum())
}

fn select_stack(emu: &mut Emulator, item: Item, id: u8) -> Result<()> {
    let (i, n) = stacks(emu, item)?
        .into_iter()
        .next()
        .context("empty stack")?;
    emu.set("wCurItem", id)?;
    emu.set("wCurItemQuantity", i)?;
    emu.set("wItemQuantity", n)?;
    Ok(())
}

#[derive(Default)]
pub(crate) struct Menu {
    selection: Option<ItemUse>,
    selected: bool,
    refusal: Option<u16>,
}

impl Menu {
    pub fn open(&mut self, emu: &mut Emulator, selection: ItemUse, refused: bool) -> Result<()> {
        ensure!(
            self.selection.is_none(),
            "item returned to the menu unexpectedly"
        );
        selection.validate(emu)?;
        if refused {
            self.refusal = Some(quantity(emu, selection.item)?);
        }
        self.selection = Some(selection);
        self.selected = false;
        emu.jump("BattleMenu_Pack")
    }
    pub fn item(&self, emu: &mut Emulator) -> Result<()> {
        let item = self.selection.context("no Bag selection")?.item;
        let entry = emu
            .stock
            .iter()
            .find(|s| s.item == item)
            .context("missing item")?;
        select_stack(emu, item, entry.id)?;
        // TMHMSubmenu.Use is the shared use entry for the battle pockets.
        emu.jump("TMHMSubmenu.Use")
    }
    pub fn target(&mut self, emu: &mut Emulator) -> Result<()> {
        let target = self.selection.context("no party item")?;
        if self.selected {
            // A failed selection can re-open the party picker. Cancel it.
            emu.reg(Register::AF, 0x10);
        } else {
            let slot = target.slot.unwrap_or(Side::Player.slot(emu)?);
            emu.set("wCurPartyMon", slot - 1)?;
            emu.set(
                "wCurPartySpecies",
                emu.read::<6>("wPartySpecies")?[usize::from(slot - 1)],
            )?;
            emu.set("wPartyMenuCursor", slot)?;
            emu.set("wMonType", 0)?;
            emu.reg(Register::AF, 0x80);
            self.selected = true;
        }
        emu.skip_display_call();
        Ok(())
    }
    pub fn movement(&self, emu: &mut Emulator, movement: crate::Move) -> Result<()> {
        let slot = emu.byte("wCurPartyMon")? + 1;
        let member = crate::state::party(emu, Side::Player, slot)?;
        let i = member
            .moves
            .iter()
            .position(|&m| m == movement)
            .context("no such move for PP restoration")?;
        emu.set("wMenuCursorY", i as u8)?;
        emu.reg(Register::AF, 0x80);
        emu.skip_display_call();
        Ok(())
    }
    pub fn returned(&mut self, emu: &Emulator) -> Result<()> {
        if let Some(n) = self.refusal.take() {
            let sel = self.selection.take().context("missing refused selection")?;
            ensure!(quantity(emu, sel.item)? == n, "refused item was consumed");
        }
        Ok(())
    }
    pub fn finish(&self) -> Result<()> {
        ensure!(self.refusal.is_none(), "item was unexpectedly accepted");
        Ok(())
    }
}
