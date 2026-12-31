use super::*;

impl Table {
    fn load_script(self) -> &'static str {
        match self {
            Pokemon => "Script_loadmonindex",
            Item => "Script_loaditemindex",
            Move => unreachable!(),
        }
    }

    fn check_script(self) -> &'static str {
        match self {
            Pokemon => "Script_checkmaplockedmons",
            Item => "Script_checkmaplockeditems",
            Move => unreachable!(),
        }
    }
}

fn reserve(table: Table, index: u16, slot: u8, via_var: bool) -> Result<()> {
    let mut b = machine()?;
    table.allocate(&mut b, 0x1200, 10)?;
    let operand = if via_var {
        let id = table.id(&mut b, index)?;
        b.set("wScriptVar", id)?;
        0
    } else {
        index
    };
    let id = with_byte(&mut b, table.load_script(), operand, slot)?;
    assert_eq!(table.entry(&b, id)?, index);
    assert_eq!(table.locked(&mut b, slot - 1)?, id);
    assert_eq!(command(&mut b, table.check_script(), &[])?, slot);
    b.set("wScriptVar", 0)?;
    table.allocate(&mut b, 0x1300, table.recent())?;
    collect(&mut b)?;
    assert_eq!(table.entry(&b, id)?, index);
    b.set("wScriptVar", id)?;
    assert_eq!(command(&mut b, table.check_script(), &[])?, slot);
    Ok(())
}

fn unreserved(table: Table, index: u16) -> Result<()> {
    let mut b = machine()?;
    let id = with_byte(&mut b, table.load_script(), index, 0)?;
    assert_eq!(table.entry(&b, id)?, index);
    assert_eq!(command(&mut b, table.check_script(), &[])?, 0);
    table.allocate(&mut b, 0x1300, table.recent())?;
    collect(&mut b)?;
    assert_eq!(table.entry(&b, id)?, 0);
    Ok(())
}

fn species_index() -> u16 {
    if GEN == 2 {
        species::MEW.id()
    } else {
        species::RAYQUAZA.id()
    }
}

#[test]
fn item_without_a_lock() -> Result<()> {
    unreserved(Item, item_index(item::MASTER_BALL))
}

#[test]
fn species_without_a_lock() -> Result<()> {
    unreserved(Pokemon, species_index())
}

macro_rules! slot {
    ($name:ident, $n:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn item_operand() -> Result<()> {
                reserve(Item, item_index(item::MASTER_BALL), $n, false)
            }

            #[test]
            fn item_from_script_variable() -> Result<()> {
                reserve(Item, item_index(item::BLUE_CARD), $n, true)
            }

            #[test]
            fn species_operand() -> Result<()> {
                reserve(Pokemon, species_index(), $n, false)
            }

            #[test]
            fn species_from_script_variable() -> Result<()> {
                reserve(Pokemon, species_index(), $n, true)
            }
        }
    };
}
slot!(first, 1);
slot!(second, 2);
slot!(third, 3);
slot!(fourth, 4);
slot!(fifth, 5);
slot!(sixth, 6);
slot!(seventh, 7);
slot!(last, 8);
