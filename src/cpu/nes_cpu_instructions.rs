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
    fn cld_does_nothing_when_the_flag_is_already_clear() {
        let mut cpu = NesCPU::new();
        let mut bus = FakeMemoryBus::new();
        let before = cpu.status.bits();

        cld(&mut cpu, &mut bus, 0);

        assert_eq!(cpu.status.bits(), before);
    }
}