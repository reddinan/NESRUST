use super::nes_cpu_instructions::{self as ins, NesCpuInstruction};

#[derive(Debug)]
pub(super) struct Opcode {
    pub(super) name: &'static str,   // "LDA"
    pub(super) mode: AddrMode,           // AddrMode::Immediate
    pub(super) cycles: u8,               // base cycles: 2
    pub(super) execute: NesCpuInstruction,  // the instruction function
}

const ILLEGAL_OPCODE: Opcode = Opcode { name: "???", mode: AddrMode::Implied, cycles: 2, execute: ins::illegal };

#[derive(Clone, Copy, Debug)]
pub enum AddrMode { Implied, Accumulator, Immediate, ZeroPage, ZeroPageX, ZeroPageY,
    Absolute, AbsoluteX, AbsoluteY, Indirect, IndirectX, IndirectY, Relative }

const fn build_opcode_table() -> [Opcode; 256] {
    // initially fill the table with all illegal opcodes so that we can instantiate the array
    // then we fill the table in one by one with the opcodes
    let mut codes = [ILLEGAL_OPCODE; 256];
    codes[0x09] = Opcode { name: "ORA", mode: AddrMode::Immediate, cycles: 2, execute: ins::ora };
    codes[0x10] = Opcode { name: "BPL", mode: AddrMode::Relative, cycles: 2, execute: ins::bpl };
    codes[0x20] = Opcode { name: "JSR", mode: AddrMode::Absolute, cycles: 6, execute: ins::jsr };

    codes[0x29] = Opcode { name: "AND", mode: AddrMode::Immediate, cycles: 2, execute: ins::and };
    codes[0x30] = Opcode { name: "BMI", mode: AddrMode::Relative, cycles: 2, execute: ins::bmi };
    codes[0x50] = Opcode { name: "BVC", mode: AddrMode::Relative, cycles: 2, execute: ins::bvc };
    codes[0x60] = Opcode { name: "RTS", mode: AddrMode::Implied, cycles: 6, execute: ins::rts };

    codes[0x70] = Opcode { name: "BVS", mode: AddrMode::Relative, cycles: 2, execute: ins::bvs };


    codes[0x78] = Opcode { name: "SEI", mode: AddrMode::Implied, cycles: 2, execute: ins::sei };
    codes[0x8D] = Opcode { name: "STA", mode: AddrMode::Absolute, cycles: 4, execute: ins::sta };
    codes[0x90] = Opcode { name: "BCC", mode: AddrMode::Relative, cycles: 2, execute: ins::bcc };

    codes[0x9A] = Opcode { name: "TXS", mode: AddrMode::Implied, cycles: 2, execute: ins::txs };
    codes[0xA2] = Opcode { name: "LDX", mode: AddrMode::Immediate, cycles: 2, execute: ins::ldx };
    codes[0xAE] = Opcode { name: "LDX ABS", mode: AddrMode::Absolute, cycles: 4, execute: ins::ldx };


    codes[0xAC] = Opcode { name: "LDY", mode: AddrMode::Absolute, cycles: 4, execute: ins::ldy };
    codes[0xAD] = Opcode { name: "LDA", mode: AddrMode::Absolute, cycles: 4, execute: ins::lda };
    codes[0xA9] = Opcode { name: "LDA", mode: AddrMode::Immediate, cycles: 2, execute: ins::lda };
    codes[0xB0] = Opcode { name: "BCS", mode: AddrMode::Relative, cycles: 2, execute: ins::bcs };
    codes[0xD0] = Opcode { name: "BNE", mode: AddrMode::Relative, cycles: 2, execute: ins::bne };
    codes[0xD8] = Opcode { name: "CLD", mode: AddrMode::Implied, cycles: 2, execute: ins::cld };

    codes[0xF0] = Opcode { name: "BEQ", mode: AddrMode::Relative, cycles: 2, execute: ins::beq };


    codes
}
pub(super) static OPCODES: [Opcode; 256] = build_opcode_table();

// Decodes a byte into the opcode and cpu instruction in the 6502. You can look up the opcode
// that each byte turns into here https://www.nesdev.org/obelisk-6502-guide/reference.html
#[inline]
pub fn decode_instruction(encoded_instruction: u8) -> &'static Opcode
{
    &OPCODES[encoded_instruction as usize]
}