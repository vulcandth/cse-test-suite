//! Write the message, author, species and stationery through GivePokeMail.
//! Its recipient is always the last party member.
use crate::support::prelude::*;
use cse_test_suite::Emulator;
use vibe_emu_core::debug::Register::BC;

const MESSAGE: [u8; 33] = [
    0x87, 0x88, 0x50, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // HI
    0x4e, 0x81, 0x98, 0x84, 0x50, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // BYE
];

pub(crate) fn write(b: &mut Emulator) -> Result<[u8; 47]> {
    let slot = b.byte("wPartyCount")?;
    let id = b.byte(&format!("wPartyMon{slot}Item"))?;
    assert_ne!(id, 0);
    b.write("wMonMailMessageBuffer", &MESSAGE)?;
    b.write(
        &format!("wPartyMon{slot}OT"),
        &[
            0x80, 0x8b, 0x88, 0x82, 0x84, 0x50, 0x50, 0x50, 0x84, 0x84, 0x50,
        ],
    )?;
    b.set(
        "wCurPartySpecies",
        b.byte(&format!("wPartyMon{slot}Species"))?,
    )?;
    b.call_with("GivePokeMail", &[(BC, u16::from(id) << 8)])?;
    let written = b.read::<47>(&format!("sPartyMon{slot}Mail"))?;
    assert_eq!(&written[..33], &MESSAGE);
    assert_eq!(written[46], id);
    Ok(written)
}

pub(crate) fn deposit(b: &mut Emulator, slot: u8) -> Result<()> {
    let original = b.read::<47>(&format!("sPartyMon{slot}Mail"))?;
    b.set("wCurPartyMon", slot - 1)?;
    b.call("SendMailToPC")?;
    assert_eq!(b.byte("sMailboxCount")?, 1);
    assert_eq!(b.byte(&format!("wPartyMon{slot}Item"))?, 0);
    assert_eq!(b.read::<47>("sMailbox1")?, original);
    Ok(())
}

pub(crate) fn attach(b: &mut Emulator, slot: u8) -> Result<()> {
    let stored = b.read::<47>("sMailbox1")?;
    b.set("wCurPartyMon", slot - 1)?;
    b.call_with("MoveMailFromPCToParty", &[(BC, 0)])?;
    assert_eq!(b.byte("sMailboxCount")?, 0);
    assert_eq!(b.read::<47>(&format!("sPartyMon{slot}Mail"))?, stored);
    Ok(())
}
