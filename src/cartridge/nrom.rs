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
    // addr here is the address in the NES memory address space so we need to convert it
    // to the local memory address.
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if(addr < 0x8000) {
            return 0;
        }

        self.rom.prg_read((addr as usize) - 0x8000)
    }

    // addr here is the address in the NES memory address space so we need to convert it
    // to the local memory address.
    fn cpu_write(&mut self, addr: u16, value: u8) {
        // do nothing
    }

    fn ppu_read(&mut self, addr: u16) -> u8 {
        debug_assert!(addr < 0x2000, "PPU read outside CHR range: {addr:#06X}");
        self.rom.chr_read(addr as usize)
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        debug_assert!(addr < 0x2000, "PPU read outside CHR range: {addr:#06X}");
        self.rom.chr_write(addr as usize, value);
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
