//! Look up every battle command the way the dispatcher does. A 16-bit
//! address alone cannot distinguish handlers in different ROM banks.
use crate::{GEN, PROFILE};
use cse_test_suite::{Emulator, Result, Rom, Side::Player};
use std::fs;
use vibe_emu_core::debug::Register::{AF, BC, HL};

// Read the intended handler names from the pinned game's table declarations.
// The linked addresses and banks come from the symbols, independently of
// the pointer bytes read by the emulated CPU.
fn handlers(rom: &Rom) -> Result<Vec<String>> {
    let base = rom.source_dir().join("data/battle");
    let files: &[&str] = if GEN == 2 {
        &["effect_command_pointers.asm"]
    } else {
        &["effect_commands_1.asm", "effect_commands_2.asm"]
    };
    let mut names = Vec::new();
    for file in files {
        for line in fs::read_to_string(base.join(file))?.lines() {
            let mut fields = line.split(';').next().unwrap().split_whitespace();
            if fields.next() == Some("dw") {
                let name = fields.next().expect("missing command handler");
                assert!(fields.next().is_none(), "{line}");
                names.push(name.to_owned());
            }
        }
    }
    if GEN == 2 {
        // The first Core opcode is 1. The padding word precedes the table.
        assert_eq!(names.remove(0), "0");
    }
    assert_eq!(names.len(), if GEN == 2 { 175 } else { 178 });
    Ok(names)
}

#[test]
fn every_command_reaches_its_handler() -> Result<()> {
    let mut b = Emulator::new(PROFILE, Player)?;
    let rom = Rom::configured(PROFILE)?;
    let table = rom.symbol("BattleCommandPointers")?;
    let dispatcher = rom.symbol("DoMove.ReadMoveEffectCommand")?;
    for (i, name) in handlers(&rom)?.iter().enumerate() {
        let index = i as u16;
        let expected = rom.symbol(name)?;
        let (cpu, bank) = if GEN == 2 {
            // GetFarWord restores the executing bank before the local jump.
            let address = table.address + 2 * index;
            let cpu = b.call_with("GetFarWord", &[(AF, table.bank << 8), (HL, address)])?;
            (cpu, dispatcher.bank)
        } else {
            let cpu = b.call_with(
                "LoadDoubleIndirectPointer",
                &[(AF, table.bank << 8), (HL, table.address), (BC, index)],
            )?;
            let bank = u16::from(cpu.a);
            (cpu, bank)
        };
        let address = u16::from_be_bytes([cpu.h, cpu.l]);
        // Fixed-bank handlers such as DoNothing are visible in every bank.
        let bank = if address < 0x4000 { 0 } else { bank };
        let opcode = index + u16::from(GEN == 2);
        assert_eq!(
            (bank, address),
            (expected.bank, expected.address),
            "command {opcode:#04x} ({name})"
        );
    }
    Ok(())
}
