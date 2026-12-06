use bitflags::bitflags;

mod nrom;
use nrom::Nrom;

mod romdata;
pub use romdata::{HeaderFlags, Mirroring, RomData};

#[derive(Debug)]
pub enum LoadError {
    TooShort,
    BadMagic,
    UnsupportedMapper(u8),
}

// the interface everything else uses: this is "the cartridge"
pub trait Cartridge: std::fmt::Debug {
    fn cpu_read(&mut self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, value: u8);
    fn ppu_read(&mut self, addr: u16) -> u8;
    fn ppu_write(&mut self, addr: u16, value: u8);
    fn mirroring(&self) -> Mirroring;
    fn rom_data(&self) -> &RomData;
    fn name(&self) -> &'static str;
    fn irq(&self) -> bool {
        false
    }
}

// Loads the rom file into a cartridge
pub fn load_ines(data: &[u8]) -> Result<Box<dyn Cartridge>, LoadError> {
    if data.len() < 16 {
        return Err(LoadError::TooShort);
    }

    if &data[0..4] != b"NES\x1A" {
        return Err(LoadError::BadMagic);
    }

    // The iNES header (16 bytes)
    //
    // iNES bytes 0–3	NES followed by 0x1A
    if data.len() < 16 {
        return Err(LoadError::TooShort);
    }

    if &data[0..4] != b"NES\x1A" {
        return Err(LoadError::BadMagic);
    }

    // iNES byte 4	PRG ROM size in 16 KB units
    let prg_num_banks = data[4];
    let prg_size = prg_num_banks as usize * 16 * 1024;

    // iNES byte 5	CHR ROM size in 8 KB units (0 means the cart uses CHR RAM)
    let chr_num_banks = data[5];
    let chr_size = chr_num_banks as usize * 8 * 1024;

    // iNES byte 6	Flags: bit 0 mirroring (0 horizontal, 1 vertical),
    //             bit 2 has trainer,
    //             bit 3 four-screen,
    //             bits 4–7 low nibble of mapper number
    // iNES byte 7	Bits 4–7 are the high nibble of the mapper number
    let header_flags = HeaderFlags::from_bits_truncate(data[6]);

    // Get the mapper that this cartridge uses
    let mapper_id = (data[7] & 0xF0) | (data[6] >> 4);
    let mirroring = if header_flags.contains(HeaderFlags::FOUR_SCREEN) {
        Mirroring::FourScreen
    } else if header_flags.contains(HeaderFlags::VERTICAL_MIRROR) {
        Mirroring::Vertical
    } else {
        Mirroring::Horizontal
    };

    // If the rom contains a trainer then the trainer will be the 512 bytes following the header
    // and thus we need to skip it
    let prg_start = 16
        + if header_flags.contains(HeaderFlags::TRAINER) {
            512
        } else {
            0
        };
    let chr_start = prg_start + prg_size;
    if data.len() < chr_start + chr_size {
        return Err(LoadError::TooShort);
    }

    let prg = data[prg_start..chr_start].to_vec();
    let chr = data[chr_start..chr_start + chr_size].to_vec();

    match mapper_id {
        0 => Ok(Box::new(Nrom::new(RomData::new(
            prg,
            prg_num_banks,
            prg_size,
            prg_start,
            chr,
            chr_num_banks,
            chr_size,
            chr_start,
            header_flags,
            mirroring,
        )))),
        id => Err(LoadError::UnsupportedMapper(id)),
    }
}
