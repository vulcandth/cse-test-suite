//! Both the active and last saved box pointers own their records. These
//! checks need only the pointers. No synthetic record is ever decoded.
use super::{storage::*, *};

fn pack(b: &mut Emulator, used: u16) -> Result<()> {
    let mut meta = [0; 33 * 30];
    // Leave slot one free. Fill the rest of the current boxes, then
    // continue into the backup boxes with distinct database entries.
    for i in 1..=used {
        let box_base = usize::from(i / 20) * 33;
        let slot = usize::from(i % 20);
        let count = u16::from(LAST);
        meta[box_base + slot] = ((i - 1) % count) as u8 + 1;
        if i > count {
            meta[box_base + 20 + slot / 8] |= 1 << (slot % 8);
        }
    }
    b.write("sNewBox1", &meta[..33 * 15])?;
    b.write("sBackupNewBox1", &meta[33 * 15..])?;
    Ok(())
}
fn count(free: u16) -> Result<()> {
    let mut b = empty_boxes()?;
    pack(&mut b, 2 * u16::from(LAST) - free)?;
    let available = b.call("CheckFreeDatabaseEntries")?.a;
    assert_eq!(available, free.min(255) as u8);
    assert_eq!(b.byte("hSRAMBank")?, 0xff);
    Ok(())
}

fn request(free: u8, amount: u8) -> Result<()> {
    let mut b = empty_boxes()?;
    pack(&mut b, 2 * u16::from(LAST) - u16::from(free))?;
    b.call("FlushStorageSystem")?;
    let cpu = b.call_with("EnsureStorageSpace", &[(AF, pair(amount, 0))])?;
    assert_eq!(cpu.f & ZERO != 0, amount <= free);
    Ok(())
}
fn allocate(free: u8, stale: bool) -> Result<()> {
    let mut b = empty_boxes()?;
    let total = 2 * u16::from(LAST);
    pack(&mut b, total - u16::from(free))?;
    b.call("FlushStorageSystem")?;
    if stale {
        b.call_with("SetStorageAllocationFlag", &[(DE, pair(2, LAST))])?;
    }
    let cpu = b.call("NewStorageBoxPointer")?;
    if free == 0 {
        // A free box slot exists but both copies together still own every
        // record. This is the save-required result, distinct from a full PC.
        assert_eq!(cpu.f & (CARRY | ZERO), CARRY);
    } else {
        assert_eq!(cpu.f & (CARRY | ZERO), ZERO);
        assert_eq!((cpu.b, cpu.c), (1, 1));
        assert_eq!((cpu.d, cpu.e), (2, LAST + 1 - free));
    }
    Ok(())
}

fn deposit(free: u8) -> Result<()> {
    let mut b = empty_boxes()?;
    withdrawal::party(&mut b, Record::default())?;
    pack(&mut b, 2 * u16::from(LAST) - u16::from(free))?;
    b.call("FlushStorageSystem")?;
    let saved = b.read::<495>("sBackupNewBox1")?;
    let result = swap(&mut b, 2, pair(1, 1))?;
    assert_eq!(b.read::<495>("sBackupNewBox1")?, saved);
    if free == 0 {
        assert_eq!(result, 1);
        assert_eq!(b.byte("wPartyCount")?, 2);
        assert_eq!(b.byte("sNewBox1Entries")?, 0);
    } else {
        assert_eq!(result, 0);
        assert_eq!(b.byte("wPartyCount")?, 1);
        assert_eq!(b.byte("sNewBox1Entries")?, LAST);
        assert_eq!(b.byte("sNewBox1Banks")? & 1, 1);
    }
    Ok(())
}
#[test]
fn count_with_0_free() -> Result<()> {
    count(0)
}

#[test]
fn count_with_1_free() -> Result<()> {
    count(1)
}

#[test]
fn count_with_8_free() -> Result<()> {
    count(8)
}

#[test]
fn count_with_9_free() -> Result<()> {
    count(9)
}

#[test]
fn count_with_14_free() -> Result<()> {
    count(14)
}

#[test]
fn count_with_20_free() -> Result<()> {
    count(20)
}

#[test]
fn count_with_156_free() -> Result<()> {
    count(156)
}

#[test]
fn count_with_157_free() -> Result<()> {
    count(157)
}

#[test]
fn count_with_158_free() -> Result<()> {
    count(158)
}

#[test]
fn count_with_159_free() -> Result<()> {
    count(159)
}

#[test]
fn count_with_160_free() -> Result<()> {
    count(160)
}

#[test]
fn count_with_161_free() -> Result<()> {
    count(161)
}

#[test]
fn count_with_254_free() -> Result<()> {
    count(254)
}

#[test]
fn count_with_255_free() -> Result<()> {
    count(255)
}

#[test]
fn count_with_256_free() -> Result<()> {
    count(256)
}

#[test]
fn count_with_every_entry_free() -> Result<()> {
    count(2 * u16::from(LAST))
}

#[test]
fn request_1_with_0_free() -> Result<()> {
    request(0, 1)
}

#[test]
fn request_2_with_0_free() -> Result<()> {
    request(0, 2)
}

#[test]
fn request_6_with_0_free() -> Result<()> {
    request(0, 6)
}

#[test]
fn request_1_with_1_free() -> Result<()> {
    request(1, 1)
}

#[test]
fn request_2_with_1_free() -> Result<()> {
    request(1, 2)
}

#[test]
fn request_6_with_1_free() -> Result<()> {
    request(1, 6)
}

#[test]
fn request_1_with_2_free() -> Result<()> {
    request(2, 1)
}

#[test]
fn request_2_with_2_free() -> Result<()> {
    request(2, 2)
}

#[test]
fn request_6_with_2_free() -> Result<()> {
    request(2, 6)
}

#[test]
fn request_1_with_6_free() -> Result<()> {
    request(6, 1)
}

#[test]
fn request_2_with_6_free() -> Result<()> {
    request(6, 2)
}

#[test]
fn request_6_with_6_free() -> Result<()> {
    request(6, 6)
}

#[test]
fn allocate_with_0_free() -> Result<()> {
    allocate(0, false)
}

#[test]
fn deposit_with_0_free() -> Result<()> {
    deposit(0)
}

#[test]
fn allocate_with_1_free() -> Result<()> {
    allocate(1, false)
}

#[test]
fn orphan_in_last_slot_with_1_free() -> Result<()> {
    allocate(1, true)
}

#[test]
fn deposit_with_1_free() -> Result<()> {
    deposit(1)
}

#[test]
fn allocate_with_2_free() -> Result<()> {
    allocate(2, false)
}

#[test]
fn orphan_in_last_slot_with_2_free() -> Result<()> {
    allocate(2, true)
}
