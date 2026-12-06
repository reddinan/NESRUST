use super::{Cartridge, Mirroring, RomData};
/**
An impelmentation of the Nrom Cartridge mapper type. This is the earliest cartridge that exists
in the NES and also the simplest with just a single prg and chr ram
*/

#[derive(Debug)]
pub struct Nrom {
    rom: RomData,
}

impl Nrom {
    pub fn new(rom: RomData) -> Self {
        Self { rom }
    }
}

impl Cartridge for Nrom {
    fn cpu_read(&mut self, addr: u16) -> u8 {
        todo!()
    }

    fn cpu_write(&mut self, addr: u16, value: u8) {
        todo!()
    }

    fn ppu_read(&mut self, addr: u16) -> u8 {
        todo!()
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        todo!()
    }

    fn mirroring(&self) -> Mirroring {
        return self.rom.mirroring;
    }

    fn rom_data(&self) -> &RomData {
        return &self.rom;
    }

    fn name(&self) -> &'static str {
        "NROM"
    }
}
