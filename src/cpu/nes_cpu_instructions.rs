use std::process::exit;
use super::{NesCPU, StatusFlags};
use crate::memorybus::MemoryBus;

pub(super) type NesCpuInstruction = fn(&mut NesCPU, &mut dyn MemoryBus, args: u16);

pub(super) fn sei(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) {
    cpu.status.insert(StatusFlags::INTERRUPTS_DISABLED);
}

pub(super) fn cld(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) {
    cpu.status.remove(StatusFlags::DECIMAL_ENABLED);
}

pub(super) fn sta(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) {
    bus.write(arg, cpu.accumulator);
}

pub(super) fn lda(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) {
    let val: u8 = (arg & 0xFF) as u8;
    cpu.accumulator = val;
    // If the value is zero we set the zero flag
    cpu.status.set(StatusFlags::ZERO, val == 0);
    // If the top bit is high we set the negative flag
    cpu.status.set(StatusFlags::NEGATIVE, val & 0x80 != 0);
}

pub(super) fn illegal(cpu: &mut NesCPU, bus: &mut dyn MemoryBus, arg: u16) {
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
        cpu.status.insert(StatusFlags::DECIMAL_ENABLED | StatusFlags::CARRY | StatusFlags::NEGATIVE);
        let before = cpu.status.bits();

        cld(&mut cpu, &mut bus, 0);

        let expected = before & !StatusFlags::DECIMAL_ENABLED.bits();
        assert_eq!(cpu.status.bits(), expected);
    }

    #[test]
    fn lda_loads_the_value_into_the_accumulator() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        lda(&mut cpu, &mut bus, 0x42);

        assert_eq!(cpu.accumulator, 0x42);
    }

    #[test]
    fn lda_sets_zero_and_clears_negative_for_zero() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        lda(&mut cpu, &mut bus, 0x00);

        assert!(cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_sets_negative_and_clears_zero_when_bit_7_is_set() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        lda(&mut cpu, &mut bus, 0x80);

        assert!(cpu.status.contains(StatusFlags::NEGATIVE));
        assert!(!cpu.status.contains(StatusFlags::ZERO));
    }

    #[test]
    fn lda_clears_both_flags_for_a_positive_nonzero_value() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();

        lda(&mut cpu, &mut bus, 0x01);

        assert!(!cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_clears_flags_left_over_from_an_earlier_instruction() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status.insert(StatusFlags::ZERO | StatusFlags::NEGATIVE);

        lda(&mut cpu, &mut bus, 0x05);

        assert!(!cpu.status.contains(StatusFlags::ZERO));
        assert!(!cpu.status.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn lda_leaves_the_other_flags_alone() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        cpu.status.insert(StatusFlags::CARRY | StatusFlags::OVERFLOW | StatusFlags::INTERRUPTS_DISABLED);

        lda(&mut cpu, &mut bus, 0x00);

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
}