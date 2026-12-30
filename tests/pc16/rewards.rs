use super::*;

enum State {
    NoCollection,
    Recent,
    Aged,
    Held,
}
fn wait(b: &mut Emulator, id: u8, state: State) -> Result<()> {
    if matches!(state, State::Held) {
        b.set("wPartyMon1Item", id)?;
    }
    if !matches!(state, State::Recent) {
        Item.allocate(b, 0x40, 8)?;
    }
    if !matches!(state, State::NoCollection) {
        collect(b)?;
    }
    Ok(())
}
fn tower(state: State) -> Result<()> {
    let mut b = machine()?;
    b.call("BattleTower_RandomlyChooseReward")?;
    let reward = b.byte("sBattleTowerReward")?;
    let index = Item.entry(&b, reward)?;
    assert!((0x15..=0x18).contains(&index));
    wait(&mut b, reward, state)?;
    b.call("BattleTower_GiveReward")?;
    assert_eq!(b.byte("wScriptVar")?, reward);
    assert_eq!(Item.entry(&b, reward)?, index);
    Ok(())
}
fn gift(backup: bool, state: State) -> Result<()> {
    let mut b = machine()?;
    let berry = b.call_with("MysteryGiftGetItem", &[(BC, 0)])?.c;
    assert_eq!(Item.entry(&b, berry)?, item_index(item::BERRY));
    b.set("sBackupMysteryGiftItem", berry)?;
    if !backup {
        b.call("RestoreMysteryGift")?;
    }
    wait(&mut b, berry, state)?;
    if backup {
        b.call("RestoreMysteryGift")?;
    }
    assert_eq!(b.byte("sMysteryGiftItem")?, berry);
    b.call("CheckMysteryGift")?;
    assert_eq!(b.byte("wScriptVar")?, berry + 1);
    assert_eq!(Item.entry(&b, berry)?, item_index(item::BERRY));
    Ok(())
}
#[test]
fn tower_prize_without_collection() -> Result<()> {
    tower(State::NoCollection)
}

#[test]
fn tower_prize_in_recent_ring() -> Result<()> {
    tower(State::Recent)
}

#[test]
#[ignore = "Item collection sweeps the table before checking SRAM. See docs/regressions.md."]
fn tower_prize_after_aging() -> Result<()> {
    tower(State::Aged)
}

#[test]
fn tower_prize_with_party_copy() -> Result<()> {
    tower(State::Held)
}

#[test]
fn gift_before_restore_without_collection() -> Result<()> {
    gift(true, State::NoCollection)
}

#[test]
fn gift_before_restore_in_recent_ring() -> Result<()> {
    gift(true, State::Recent)
}

#[test]
#[ignore = "Item collection sweeps the table before checking SRAM. See docs/regressions.md."]
fn gift_before_restore_after_aging() -> Result<()> {
    gift(true, State::Aged)
}

#[test]
fn gift_before_restore_with_party_copy() -> Result<()> {
    gift(true, State::Held)
}

#[test]
fn gift_after_restore_without_collection() -> Result<()> {
    gift(false, State::NoCollection)
}

#[test]
fn gift_after_restore_in_recent_ring() -> Result<()> {
    gift(false, State::Recent)
}

#[test]
#[ignore = "Item collection sweeps the table before checking SRAM. See docs/regressions.md."]
fn gift_after_restore_after_aging() -> Result<()> {
    gift(false, State::Aged)
}

#[test]
fn gift_after_restore_with_party_copy() -> Result<()> {
    gift(false, State::Held)
}
