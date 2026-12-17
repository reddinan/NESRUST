mod opcodes;
use opcodes::decode_instruction;
use opcodes::AddrMode;

mod nes_cpu_instructions;

use crate::memorybus::{MemoryBus};
use bitflags::{bitflags, Flags};
use crate::cpu::opcodes::Opcode;

pub trait CPU {
    // Run the cpu for one instruction. Returns the number of cycles that this took so that you
    // can run the ppu that many times and allow it to 'catch up'
    fn step(&mut self, bus: &mut dyn MemoryBus) -> u8;
}

// The starting address of the stack
const STACK_START:u16 = 0x100;

bitflags! {
    #[derive(Debug, Clone, Copy)]
    pub struct StatusFlags: u8 {
        const CARRY     = 0b0000_0001; // C, bit 0
        const ZERO      = 0b0000_0010; // Z, bit 1
        const INTERRUPTS_DISABLED = 0b0000_0100; // I, bit 2
        const DECIMAL_ENABLED   = 0b0000_1000; // D, bit 3
        const BREAK     = 0b0001_0000; // B, bit 4
        const UNUSED    = 0b0010_0000; //    bit 5, always reads as 1
        const OVERFLOW  = 0b0100_0000; // V, bit 6
        const NEGATIVE  = 0b1000_0000; // N, bit 7
    }
}

// An Implementation of CPU that represents the nintendo
// The NES Essentially Uses a 6502 processor that does not support BCD mode so in theory
// The code here could be reused to emulate any other 6502 based system
// You can find a full instruction set refererence here
// https://www.masswerk.at/6502/6502_instruction_set.html
//
// I Copied the information from the NES PDF directly into the code here so that I can look at
// it without leaving the IDE
pub struct NesCPU {
    // Keeps track of how many cycles we have ran on the cpu
    cycles: u64,

    // The program counter is a 16-bit register which holds the address of the next instruction to be
    // executed. As instructions are executed, the value of the program counter is updated, usually
    // moving on to the next instruction in the sequence. The value can be affected by branch and
    // jump instructions, procedure calls and interrupts.
    program_counter: u16,

    // The previous value that the program counter had. We use this to calculate if we cross a
    // page boundary which would take extra cpu cycles
    old_pc: u16,

    // The stack is located at memory locations $0100-$01FF. The stack pointer is an 8-bit register
    // which serves as an offset from $0100. The stack works top-down, so when a byte is pushed
    // on to the stack, the stack pointer is decremented and when a byte is pulled from the stack,
    // the stack pointer is incremented. There is no detection of stack overflow and the stack
    // pointer will just wrap around from $00 to $FF.
    stack_ptr: u8,

    // The accumulator is an 8-bit register which stores the results of arithmetic and logic
    // operations. The accumulator can also be set to a value retrieved from memory.
    accumulator: u8,

    // The X register is an 8-bit register typically used as a counter or an offset for certain
    // addressing modes. The X register can be set to a value retrieved from memory and can be
    // used to get or set the value of the stack pointer.
    index_x: u8,

    // The Y register is an 8-bit register which is used in the same way as the X register, as a
    // counter or to store an offset. Unlike the X register, the Y register cannot affect the stack
    // pointer.
    index_y: u8,

    // The status register contains a number of single bit flags which are set or cleared when
    // instructions are executed.
    // • Carry Flag (C) - The carry flag is set if the last instruction resulted in an overflow from bit
    // 7 or an underflow from bit 0. For example performing 255 + 1 would result in an answer
    // of 0 with the carry bit set. This allows the system to perform calculations on numbers
    // longer than 8-bits by performing the calculation on the first byte, storing the carry and
    // then using that carry when performing the calculation on the second byte. The carry flag
    // can be set by the SEC (Set Carry Flag) instruction and cleared by the CLC (Clear Carry
    // Flag) instruction.
    //
    // • Zero Flag (Z) - The zero flag is set if the result of the last instruction was zero. So for
    // example 128 - 127 does not set the zero flag, whereas 128 - 128 does.
    //
    // • Interrupt Disable (I) - The interrupt disable flag can be used to prevent the system
    // responding to IRQs. It is set by the SEI (Set Interrupt Disable) instruction and IRQs will
    // then be ignored until execution of a CLI (Clear Interrupt Disable) instruction.
    //
    // • Decimal Mode (D) - The decimal mode flag is used to switch the 6502 into BCD mode.
    // However the 2A03 does not support BCD mode so although the flag can be set, its value
    // will be ignored. This flag can be set SED (Set Decimal Flag) instruction and cleared by
    // CLD (Clear Decimal Flag).
    //
    // • Break Command (B) - The break command flag is used to indicate that a BRK (Break)
    // instruction has been executed, causing an IRQ.
    //
    // • Overflow Flag (V) - The overflow flag is set if an invalid two’s complement result was
    // obtained by the previous instruction. This means that a negative result has been obtained
    // when a positive one was expected or vice versa. For example, adding two positive
    // numbers should give a positive answer. However 64 + 64 gives the result -128 due to the
    // sign bit. Therefore the overflow flag would be set. The overflow flag is determined by
    // taking the exclusive-or of the carry from between bits 6 and 7 and between bit 7 and the
    // carry flag [29]. An explanation of two’s complement can be found in Appendix A.
    // 13
    //
    // • Negative Flag (N) - Bit 7 of a byte represents the sign of that byte, with 0 being positive
    // and 1 being negative. The negative flag (also known as the sign flag) is set if this sign bit
    // is 1.
    // The flags are arranged in the status register in the order shown in figure 2-3. Bit 5 of the
    // status register is unused.
    status: StatusFlags,
}

impl std::fmt::Debug for NesCPU {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("NesCPU")
            .field("cycles", &self.cycles)
            .field("program_counter", &format_args!("{:#06X}", self.program_counter))
            .field("stack_ptr", &format_args!("{:#04X}", self.stack_ptr))
            .field("accumulator", &format_args!("{:#04X}", self.accumulator))
            .field("index_x", &format_args!("{:#04X}", self.index_x))
            .field("index_y", &format_args!("{:#04X}", self.index_y))
            .field("status", &self.status)
            .finish()
    }
}


impl NesCPU {
    // Creates a new instance of the nes cpu class initializing all values to zero
    pub fn new() -> Self {
        NesCPU {
            cycles: 0,
            program_counter: 0,
            old_pc: 0,
            stack_ptr: 0,
            accumulator: 0,
            index_x: 0,
            index_y: 0,
            status: StatusFlags::UNUSED,
        }
    }

    // Simulates pressing the reset button on the console by setting values to their intitial
    // states. Note that the registers A, X and Y do not get reset and will continue
    // to have their values they had before the reset.
    pub fn reset(&mut self, bus: &mut dyn MemoryBus) {
        // We load the program counter (a u16) with the values of memory bus address space
        // the nes cpu is little endian so we need to flip the position of the bytes
        // in a lot of nes games this value will end up being 0x8000 which is the
        // first index in the cartridge program rom
        let pc_low_byte = bus.read(0xFFFC) as u16;
        let pc_high_byte = bus.read(0xFFFD) as u16;
        self.program_counter = (pc_high_byte << 8) | pc_low_byte;

        // The stack pointer points at the address 0x100 (start of stack) + stack pointer.
        // Due to a quirk in the NES the stack ptr is set to 0xFD on reset and then
        // the game itself will set it to 0xFF
        self.stack_ptr = 0xFD;

        // Disables Interrupts
        self.status.insert(StatusFlags::INTERRUPTS_DISABLED);
        (self.status).insert(StatusFlags::UNUSED);

        // The reset process takes seven cycles so we need to start the cycle count at 7. This
        // doesn't really matter but if you dont do this then your cycle count will not
        // line up 1:1 with the cycle count shown in the NES test roms that let us
        // debug the emulator
        self.cycles = 7;
    }

    // Loads the value that the program counter is looking at. Once loaded the program counter
    // register automatically moves to the next item so that we fetch something new in the
    // next cycle
    fn fetch_prog_counter_byte(&mut self, bus: &mut dyn MemoryBus) -> u8 {
        let retval = bus.read(self.program_counter);
        self.program_counter = self.program_counter.wrapping_add(1);
        retval
    }

    fn calculate_memory_address(&mut self, bus: &mut dyn MemoryBus, mode: AddrMode) -> u16 {
        match mode {
            AddrMode::Implied => 0,
            AddrMode::Immediate => {
                let addr = self.program_counter;
                self.program_counter = self.program_counter.wrapping_add(1);
                addr
            }
            AddrMode::Absolute => {
                // 6502 is little endian so we swap the bytes
                let lo = self.fetch_prog_counter_byte(bus) as u16;
                let hi = self.fetch_prog_counter_byte(bus) as u16;

                (hi << 8) | lo
            }
            AddrMode::Relative => {
                self.fetch_prog_counter_byte(bus) as u16
            }
            _ => 0
        }
    }

    // Checks if the current action crossed over to a new page.
    // Returns the number of cycles that this action took
    fn calculate_page_break(&self)->u8 {
        if(self.old_pc & 0xFF00 != self.program_counter & 0xFF00) {
            return 2;
        }
        0
    }

    // Checks to see if an interrupt is pending that the cpu must handle.
    fn check_for_interrupts(&mut self, bus: &mut dyn MemoryBus)->bool {
        if(bus.poll_nmi()) {
            println!("NMI VBLANK FIRED");
            self.start_interrupt(bus, 0xFFFA);
            return true;
        }
        else if(bus.poll_irq() && (!self.status.contains(StatusFlags::INTERRUPTS_DISABLED))) {
            println!("IRQ FIRED");
            self.start_interrupt(bus, 0xFFFE);
            return true;
        }

        false
    }

    fn start_interrupt(&mut self, bus: &mut dyn MemoryBus, address:u16) {
        // push the program counter on to the stack high then low byte
        self.stack_push(bus, (self.program_counter >> 8) as u8);
        self.stack_push(bus, (self.program_counter & 0x00FF) as u8);

        // push the cpu status flags on to the stack
        let mut pushed = self.status;
        pushed.remove(StatusFlags::BREAK);
        pushed.insert(StatusFlags::UNUSED);
        self.stack_push(bus, pushed.bits());

        // set program counter to the address provided
        self.program_counter = (bus.read(address) as u16) | (bus.read(address+1) as u16) << 8;

        // disable interrupts while the interrupt is happening
        self.status.insert(StatusFlags::INTERRUPTS_DISABLED);
    }

    // push a value on to the stack
    fn stack_push(&mut self, bus: &mut dyn MemoryBus, value:u8) {
        bus.write(STACK_START + self.stack_ptr as u16, value);
        self.stack_ptr = self.stack_ptr.wrapping_sub(1);
    }

    // pop a value off of the stack
    fn stack_pull(&mut self, bus: &mut dyn MemoryBus, value:u8)->u8 {
        self.stack_ptr = self.stack_ptr.wrapping_add(1);
        bus.read(STACK_START + self.stack_ptr as u16)
    }
}

impl CPU for NesCPU {
    fn step(&mut self, bus: &mut dyn MemoryBus) -> u8 {
        let mut cycles:u8 = 0;

        if(self.check_for_interrupts(bus)) {
            cycles = 7;
        }
        else {
            // update the current program counter in case we have a page cross
            self.old_pc = self.program_counter;

            // Fetch the opcode of the instruction from the program counter
            let opcode = self.fetch_prog_counter_byte(bus);
            println!("got opcode: {opcode:02X}");

            // Decode the opcode into a cpu instruction that we can execute
            let instruction = decode_instruction(opcode);
            println!("instruction: {:?}", instruction);

            // Calculate the memory address based on the addressing mode of the cpu instruction
            let address = self.calculate_memory_address(bus, instruction.mode);
            println!("address: {address:02x}");
            let extra_cycles = (instruction.execute)(self, bus, address);

            // Calculate how many cpu cycles that this action took
            let cycles = instruction.cycles + extra_cycles;
        }

        // calculate how many cycles it took and return that value so that we can run the ppu
        // and apu for the same amount
        self.cycles = self.cycles + cycles as u64;
        println!("Took {cycles} cycles");
        println!();

        cycles
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memorybus::fake_memory_bus::FakeMemoryBus;

    #[test]
    fn reset_loads_pc_from_vector() {
        let mut bus = FakeMemoryBus::new();
        bus.mem[0xFFFC] = 0x34; // low byte
        bus.mem[0xFFFD] = 0x12; // high byte
        let mut cpu = NesCPU::new();

        cpu.reset(&mut bus);

        assert_eq!(cpu.program_counter, 0x1234);
    }

    #[test]
    fn reset_sets_sp_status_and_cycles() {
        let mut bus = FakeMemoryBus::new();
        let mut cpu = NesCPU::new();

        cpu.reset(&mut bus);

        assert_eq!(cpu.stack_ptr, 0xFD);
        assert_eq!(cpu.status.bits(), 0x24);
        assert!(cpu.status.contains(StatusFlags::UNUSED));
        assert!(cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));

        assert_eq!(cpu.cycles, 7);
    }

    #[test]
    fn reset_keeps_a_x_y() {
        let mut bus = FakeMemoryBus::new();
        let mut cpu = NesCPU::new();
        cpu.accumulator = 0x11;
        cpu.index_x = 0x22;
        cpu.index_y = 0x33;

        cpu.reset(&mut bus);

        assert_eq!(cpu.accumulator, 0x11);
        assert_eq!(cpu.index_x, 0x22);
        assert_eq!(cpu.index_y, 0x33);
    }

    #[test]
    fn fetch_prog_counter_byte_reads_and_advances_pc() {
        let mut bus = FakeMemoryBus::new();
        bus.mem[0x8000] = 0xA9;
        bus.mem[0x8001] = 0x42;
        bus.mem[0x8002] = 0x69;
        let mut cpu = NesCPU::new();
        cpu.program_counter = 0x8000;

        let first = cpu.fetch_prog_counter_byte(&mut bus);
        let second = cpu.fetch_prog_counter_byte(&mut bus);

        assert_eq!(first, 0xA9);
        assert_eq!(second, 0x42);
        assert_eq!(cpu.program_counter, 0x8002);
        assert_eq!(bus.mem[cpu.program_counter as usize], 0x69);
    }

    #[test]
    fn fetch_prog_counter_byte_wraps_pc_at_ffff() {
        let mut bus = FakeMemoryBus::new();
        bus.mem[0xFFFF] = 0x77;
        let mut cpu = NesCPU::new();
        cpu.program_counter = 0xFFFF;

        let byte = cpu.fetch_prog_counter_byte(&mut bus);

        assert_eq!(byte, 0x77);
        assert_eq!(cpu.program_counter, 0x0000);
    }

    #[test]
    fn implied_mode_does_not_read_or_move_pc() {
        let mut bus = FakeMemoryBus::new();
        let mut cpu = NesCPU::new();
        cpu.program_counter = 0x8000;

        let address = cpu.calculate_memory_address(&mut bus, AddrMode::Implied);

        assert_eq!(address, 0);
        assert_eq!(cpu.program_counter, 0x8000);
    }

    #[test]
    fn immediate_mode_returns_the_operand_address_and_advances_pc() {
        let mut bus = FakeMemoryBus::new();
        bus.mem[0x8000] = 0x42;
        let mut cpu = NesCPU::new();
        cpu.program_counter = 0x8000;

        let address = cpu.calculate_memory_address(&mut bus, AddrMode::Immediate);

        assert_eq!(address, 0x8000); // the address of the operand byte
        assert_eq!(bus.mem[address as usize], 0x42);
        assert_eq!(cpu.program_counter, 0x8001);
    }

    #[test]
    fn absolute_mode_reads_a_little_endian_address() {
        let mut bus = FakeMemoryBus::new();
        bus.mem[0x8000] = 0x34; // low byte first
        bus.mem[0x8001] = 0x12;
        let mut cpu = NesCPU::new();
        cpu.program_counter = 0x8000;

        let address = cpu.calculate_memory_address(&mut bus, AddrMode::Absolute);

        assert_eq!(address, 0x1234);
        assert_eq!(cpu.program_counter, 0x8002);
    }
}
