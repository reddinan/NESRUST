use super::{NesCPU, StatusFlags};
use crate::memorybus::MemoryBus;
use std::process::exit;

// Represents a cpu instruction in the NES. Returns a u8 value indicating extra cpu cycles
// that were required due to page changes or branching
pub(super) type NesCpuInstruction = fn(&mut NesCPU, &mut dyn MemoryBus, args: u16) -> u8;

pub(super) fn sei(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.status.insert(StatusFlags::INTERRUPTS_DISABLED);
    0
}

pub(super) fn cld(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.status.remove(StatusFlags::DECIMAL_ENABLED);
    0
}

pub(super) fn sta(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    bus.write(arg, cpu.accumulator);
    0
}

pub(super) fn txs(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.stack_ptr = cpu.index_x;
    0
}

pub(super) fn lda(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.accumulator = load_register(cpu, bus, arg);
    0
}

pub(super) fn ldy(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.index_y = load_register(cpu, bus, arg);
    0
}

pub(super) fn ldx(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    cpu.index_x = load_register(cpu, bus, arg);
    0
}

fn load_register(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let val: u8 = bus.read(arg);
    println!("Loading {:02x} into register", val);
    set_zero_negative_flags(cpu, val);
    val
}

fn set_zero_negative_flags(cpu: &mut NesCPU, val: u8) {
    // If the value is zero we set the zero flag
    cpu.status.set(StatusFlags::ZERO, val == 0);
    // If the top bit is high we set the negative flag
    cpu.status.set(StatusFlags::NEGATIVE, val & 0x80 != 0);
}

/****************
BRANCHING INSTRUCTIONS
 */

pub(super) fn bmi(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(cpu.status.contains(StatusFlags::NEGATIVE), cpu, arg)
}

pub(super) fn beq(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(cpu.status.contains(StatusFlags::ZERO), cpu, arg)
}

pub(super) fn bne(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(!cpu.status.contains(StatusFlags::ZERO), cpu, arg)
}

pub(super) fn bpl(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(!cpu.status.contains(StatusFlags::NEGATIVE), cpu, arg)
}

pub(super) fn bvc(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(!cpu.status.contains(StatusFlags::OVERFLOW), cpu, arg)
}

pub(super) fn bvs(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(cpu.status.contains(StatusFlags::OVERFLOW), cpu, arg)
}

pub(super) fn bcc(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(!cpu.status.contains(StatusFlags::CARRY), cpu, arg)
}

pub(super) fn bcs(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    branch(cpu.status.contains(StatusFlags::CARRY), cpu, arg)
}

fn branch(checked_value: bool, cpu: &mut NesCPU, arg: u16) -> u8 {
let old_pc = cpu.program_counter;
    let signedRelative = arg as u8 as i8;
    let mut extra_cycles = 0;

    // You do the actual branch check in the top level method this allows us to reuse the code
    if (checked_value) {
        cpu.program_counter = cpu
            .program_counter
            .wrapping_add_signed(signedRelative as i16);
        extra_cycles = 1;

        // Checks if the current action crossed over to a new page.
        // Returns the number of cycles that this action took
        if (old_pc & 0xFF00 != cpu.program_counter & 0xFF00) {
            extra_cycles += 1;
        }

        println!("Following branch  pc:{:02x}", cpu.program_counter);
    } else {
        println!("No branch");
    }

    extra_cycles
}

/*
BITWISE INSTRUCTIONS
 */
pub(super) fn and(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let val = bus.read(arg);
    cpu.accumulator &= val;
    set_zero_negative_flags(cpu, cpu.accumulator);
    0
}

pub(super) fn ora(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let val = bus.read(arg);
    cpu.accumulator |= val;
    set_zero_negative_flags(cpu, cpu.accumulator);
    0
}

pub(super) fn lsr(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let val = bus.read(arg);
    cpu.accumulator >>= val;
    set_zero_negative_flags(cpu, cpu.accumulator);
    0
}


/*
JUMP INSTRUCTIONS
 */
pub(super) fn jsr(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let return_address = cpu.program_counter.wrapping_sub(1);
    cpu.stack_push(bus, (return_address >> 8) as u8);
    cpu.stack_push(bus, (return_address & 0x00FF) as u8);
    cpu.program_counter = arg;
    0
}

pub(super) fn rts(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    let mut return_address:u16 = cpu.stack_pull(bus) as u16;
    return_address |= (cpu.stack_pull(bus) as u16) << 8;
    cpu.program_counter = return_address.wrapping_add(1);
    0
}


pub(super) fn illegal(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) -> u8 {
    println!("Illegal instruction called");
    exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memorybus::fake_memory_bus::FakeMemoryBus;

    #[test]
    fn sei_sets_the_interrupt_disable_flag() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        assert!(!cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));

        sei(&mut cpu, &mut bus, 0);

        assert!(cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));
    }

    #[test]
    fn sei_leaves_the_other_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        let before = cpu.status.bits();

        sei(&mut cpu, &mut bus, 0);

        let expected = before | StatusFlags::INTERRUPTS_DISABLED.bits();
        assert_eq!(cpu.status.bits(), expected);
    }

    #[test]
    fn cld_clears_the_decimal_flag() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // the flag starts cleared, so set it first to prove cld actually clears it
        cpu.status.insert(StatusFlags::DECIMAL_ENABLED);
        assert!(cpu.status.contains(StatusFlags::DECIMAL_ENABLED));

        cld(&mut cpu, &mut bus, 0);

        assert!(!cpu.status.contains(StatusFlags::DECIMAL_ENABLED));
    }

    #[test]
    fn cld_leaves_the_other_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status
            .insert(StatusFlags::DECIMAL_ENABLED | StatusFlags::CARRY | StatusFlags::NEGATIVE);
        let before = cpu.status.bits();

        cld(&mut cpu, &mut bus, 0);

        let expected = before & !StatusFlags::DECIMAL_ENABLED.bits();
        assert_eq!(cpu.status.bits(), expected);
    }

    #[test]
    fn lda_loads_the_value_into_the_accumulator() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x42;

        lda(&mut cpu, &mut bus, 0x0200);

        assert_eq!(cpu.accumulator, 0x42);
    }

    #[test]
    fn lda_sets_zero_and_clears_negative_for_zero() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x00;

        lda(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_sets_negative_and_clears_zero_when_bit_7_is_set() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x80;

        lda(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::NEGATIVE));
        assert!(!cpu.status.contains(StatusFlags::ZERO));
    }

    #[test]
    fn lda_clears_both_flags_for_a_positive_nonzero_value() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x01;

        lda(&mut cpu, &mut bus, 0x0200);

        assert!(!cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_clears_flags_left_over_from_an_earlier_instruction() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status.insert(StatusFlags::ZERO | StatusFlags::NEGATIVE);

        bus.mem[0x0200] = 0x05;

        lda(&mut cpu, &mut bus, 0x0200);

        assert!(!cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_leaves_the_other_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status
            .insert(StatusFlags::CARRY | StatusFlags::OVERFLOW | StatusFlags::INTERRUPTS_DISABLED);

        bus.mem[0x0200] = 0x00;

        lda(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::CARRY));
        assert!(cpu.status.contains(StatusFlags::OVERFLOW));
        assert!(cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));
    }

    #[test]
    fn lda_immediate_runs_through_step() {
        use crate::cpu::CPU;

        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // A9 42 = LDA #$42
        bus.mem[0x8000] = 0xA9;
        bus.mem[0x8001] = 0x42;
        cpu.program_counter = 0x8000;

        let cycles = cpu.step(&mut bus);

        assert_eq!(cpu.accumulator, 0x42);
        assert_eq!(cpu.program_counter, 0x8002); // opcode + one operand byte
        assert_eq!(cycles, 2);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn cld_does_nothing_when_the_flag_is_already_clear() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        let before = cpu.status.bits();

        cld(&mut cpu, &mut bus, 0);

        assert_eq!(cpu.status.bits(), before);
    }

    #[test]
    fn sta_stores_the_accumulator_at_the_address() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.accumulator = 0x42;

        sta(&mut cpu, &mut bus, 0x0200);

        assert_eq!(bus.mem[0x0200], 0x42);
    }

    #[test]
    fn sta_leaves_the_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.accumulator = 0x00; // a load of this would set the zero flag
        let before = cpu.status.bits();

        sta(&mut cpu, &mut bus, 0x0200);

        assert_eq!(cpu.status.bits(), before);
    }

    #[test]
    fn sta_absolute_runs_through_step() {
        use crate::cpu::CPU;

        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // 8D 00 02 = STA $0200
        bus.mem[0x8000] = 0x8D;
        bus.mem[0x8001] = 0x00;
        bus.mem[0x8002] = 0x02;
        cpu.accumulator = 0x5A;
        cpu.program_counter = 0x8000;

        let cycles = cpu.step(&mut bus);

        assert_eq!(bus.mem[0x0200], 0x5A);
        assert_eq!(cpu.program_counter, 0x8003); // opcode + two operand bytes
        assert_eq!(cycles, 4);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn a_small_program_runs_from_start_to_finish() {
        use crate::cpu::CPU;

        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // SEI, CLD, LDA #$42, STA $0200
        let program = [0x78, 0xD8, 0xA9, 0x42, 0x8D, 0x00, 0x02];
        bus.mem[0x8000..0x8000 + program.len()].copy_from_slice(&program);
        cpu.program_counter = 0x8000;
        cpu.status.insert(StatusFlags::DECIMAL_ENABLED); // so CLD has something to clear

        for _ in 0..4 {
            cpu.step(&mut bus);
        }

        assert!(cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));
        assert!(!cpu.status.contains(StatusFlags::DECIMAL_ENABLED));
        assert_eq!(cpu.accumulator, 0x42);
        assert_eq!(bus.mem[0x0200], 0x42);
        assert_eq!(cpu.program_counter, 0x8007);
        assert_eq!(cpu.cycles, 2 + 2 + 2 + 4);
    }

    #[test]
    fn txs_copies_x_into_the_stack_pointer() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.index_x = 0xFF;

        txs(&mut cpu, &mut bus, 0);

        assert_eq!(cpu.stack_ptr, 0xFF);
        assert_eq!(cpu.index_x, 0xFF); // x is not changed
    }

    #[test]
    fn txs_does_not_touch_the_flags() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // a zero and a negative value would both change the flags if txs affected them
        for x in [0x00, 0x80] {
            cpu.index_x = x;
            let before = cpu.status.bits();

            txs(&mut cpu, &mut bus, 0);

            assert_eq!(cpu.status.bits(), before);
        }
    }

    #[test]
    fn ldx_loads_the_value_into_x() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x42;

        ldx(&mut cpu, &mut bus, 0x0200);

        assert_eq!(cpu.index_x, 0x42);
        assert_eq!(cpu.accumulator, 0x00); // only x changes
    }

    #[test]
    fn ldx_sets_zero_and_clears_negative_for_zero() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x00;

        ldx(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn ldx_sets_negative_and_clears_zero_when_bit_7_is_set() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        bus.mem[0x0200] = 0x80;

        ldx(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::NEGATIVE));
        assert!(!cpu.status.contains(StatusFlags::ZERO));
    }

    #[test]
    fn ldx_clears_flags_left_over_from_an_earlier_instruction() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status.insert(StatusFlags::ZERO | StatusFlags::NEGATIVE);

        bus.mem[0x0200] = 0x05;

        ldx(&mut cpu, &mut bus, 0x0200);

        assert!(!cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn ldx_leaves_the_other_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status
            .insert(StatusFlags::CARRY | StatusFlags::OVERFLOW | StatusFlags::INTERRUPTS_DISABLED);

        bus.mem[0x0200] = 0x00;

        ldx(&mut cpu, &mut bus, 0x0200);

        assert!(cpu.status.contains(StatusFlags::CARRY));
        assert!(cpu.status.contains(StatusFlags::OVERFLOW));
        assert!(cpu.status.contains(StatusFlags::INTERRUPTS_DISABLED));
    }

    #[test]
    fn ldx_immediate_runs_through_step() {
        use crate::cpu::CPU;

        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // A2 10 = LDX #$10
        bus.mem[0x8000] = 0xA2;
        bus.mem[0x8001] = 0x10;
        cpu.program_counter = 0x8000;

        let cycles = cpu.step(&mut bus);

        assert_eq!(cpu.index_x, 0x10);
        assert_eq!(cpu.program_counter, 0x8002);
        assert_eq!(cycles, 2);
    }

    #[test]
    fn ldx_then_txs_sets_up_the_stack_like_a_game_does() {
        use crate::cpu::CPU;

        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        // LDX #$FF, TXS
        let program = [0xA2, 0xFF, 0x9A];
        bus.mem[0x8000..0x8000 + program.len()].copy_from_slice(&program);
        cpu.program_counter = 0x8000;

        cpu.step(&mut bus);
        cpu.step(&mut bus);

        assert_eq!(cpu.stack_ptr, 0xFF);
        assert_eq!(cpu.program_counter, 0x8003);
        assert_eq!(cpu.cycles, 2 + 2);
    }
}
