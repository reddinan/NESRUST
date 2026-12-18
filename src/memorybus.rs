use crate::cartridge::Cartridge;
use crate::cpu::CPU;
use crate::ppu::ppu_registers::PpuRegisters;

#[cfg(test)]
pub mod fake_memory_bus;

const RAM_SIZE: usize = 0x800;

pub trait MemoryBus: std::fmt::Debug {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
    fn poll_nmi(&mut self) -> bool { false }
    fn poll_irq(&mut self) -> bool { false }
    fn request_nmi(&mut self){}
    fn request_irq(&mut self){}
}

#[derive(Debug)]
pub struct NintendoBus {
    ram: [u8; RAM_SIZE],
    ppu: PpuRegisters,
    //apu: Apu,
    cartridge: Box<dyn Cartridge>,
    dma_stall: u16,

    // A flag that tells the cpu that an nmi (typically vblank) is ready to fire
    // the system has no way to keep track of this between cycles because on
    // real hardware it would happen immediately
    nmi_pending: bool,
}

impl NintendoBus {
    pub fn new(cartridge: Box<dyn Cartridge>) -> Self {
        NintendoBus {
            ram: [0; RAM_SIZE],
            ppu: PpuRegisters::new(),
            //apu: Apu::new(),
            cartridge,
            dma_stall: 0,
            nmi_pending: false,
        }
    }
}

impl MemoryBus for NintendoBus {
    fn read(&mut self, addr: u16) -> u8 {
        let retval = match addr {
            0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)],
            0x2000..=0x3FFF => self.ppu.read(addr, &mut *self.cartridge),
            0x4000..=0x401F => todo!(), // APU status, controllers at $4016/$4017
            _ => self.cartridge.cpu_read(addr),
        };

        println!("READ: ${:04x} = ${:02x}", addr, retval);
        retval
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)] = value,
            0x2000..=0x3FFF => self.ppu.write(addr, value),
            0x4014 => todo!(),          // OAM DMA, sets self.dma_stall
            0x4000..=0x401F => todo!(), // APU registers, controller strobe
            _ => self.cartridge.cpu_write(addr, value),
        }
    }

    // Returns true if we have a non maskable interrupt (aka vblank) pending
    // The CPU checks this and if true is returned we jump to the nmi
    // interrupt handler address
    fn poll_nmi(&mut self) -> bool {
        std::mem::take(&mut self.nmi_pending)
    }

    // Requests nmi on the next cycle
    fn request_nmi(&mut self){ self.nmi_pending = true; }

    // Returns true if we have a maskable interrupt pending. The CPU checks this
    // and if true jumps to the irq interrupt address
    fn poll_irq(&mut self) -> bool { false }
}
