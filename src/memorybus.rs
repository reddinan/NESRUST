use crate::cartridge::Cartridge;

#[cfg(test)]
pub mod fake_memory_bus;

const RAM_SIZE: usize = 0x800;

pub trait MemoryBus: std::fmt::Debug {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
}

#[derive(Debug)]
pub struct NintendoBus {
    ram: [u8; RAM_SIZE],
    //ppu: Ppu,
    //apu: Apu,
    cartridge: Box<dyn Cartridge>,
    dma_stall: u16,
}

impl NintendoBus {
    pub fn new(cartridge: Box<dyn Cartridge>) -> Self {
        NintendoBus {
            ram: [0; RAM_SIZE],
            //ppu: Ppu::new(),
            //apu: Apu::new(),
            cartridge,
            dma_stall: 0,
        }
    }
}

impl MemoryBus for NintendoBus {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)],
            0x2000..=0x3FFF => todo!(), //self.ppu.read_reg((addr & 7) as u8, &mut *self.cartridge),
            0x4000..=0x401F => todo!(), // APU status, controllers at $4016/$4017
            _ => self.cartridge.cpu_read(addr),
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)] = value,
            0x2000..=0x3FFF => todo!(), //self.ppu.write_reg((addr & 7) as u8, value, &mut *self.cartridge),
            0x4014 => todo!(),          // OAM DMA, sets self.dma_stall
            0x4000..=0x401F => todo!(), // APU registers, controller strobe
            _ => self.cartridge.cpu_write(addr, value),
        }
    }
}
