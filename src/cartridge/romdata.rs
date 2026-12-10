use bitflags::bitflags;
#[derive(Debug, Clone, Copy)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    FourScreen,
}

bitflags! {
    #[derive(Debug, Clone, Copy)]
    pub struct HeaderFlags: u8 {
        const VERTICAL_MIRROR    = 0b0000_0001;
        const BATTERY     = 0b0000_0010;
        const TRAINER     = 0b0000_0100;
        const FOUR_SCREEN = 0b0000_1000;
    }
}

// the raw ROM contents, shared by every cartridge type
#[derive(Debug)]
pub struct RomData {
    pub prg: Vec<u8>,
    pub prg_num_banks: u8,
    pub prg_size: usize,
    pub prg_start: usize,
    pub chr: Vec<u8>,
    pub chr_num_banks: u8,
    pub chr_size: usize,
    pub chr_start: usize,
    pub chr_is_ram: bool,
    pub flags: HeaderFlags,
    pub mirroring: Mirroring,
}

impl RomData {
    pub fn new(
        prg: Vec<u8>,
        prg_num_banks: u8,
        prg_size: usize,
        prg_start: usize,
        chr: Vec<u8>,
        chr_num_banks: u8,
        chr_size: usize,
        chr_start: usize,
        flags: HeaderFlags,
        mirroring: Mirroring,
    ) -> Self {
        // According to the iNES header if character rom is 0 then chr is 8kb ram that
        // can be written to
        let chr_is_ram = chr.is_empty();
        let chr = if chr_is_ram { vec![0; 8 * 1024] } else { chr };

        Self {
            prg,
            prg_num_banks,
            prg_size,
            prg_start,
            chr,
            chr_num_banks,
            chr_size,
            chr_start,
            chr_is_ram,
            flags,
            mirroring,
        }
    }

    /**
    * Fetches data from the program rom.
    * Offset is the address to fetch the data from computed from the nes memory map which starts
    at 0x8000. We store program rom in a separate array so we need to subtract at least that
    much from the memory address that the nes asks for
    */
    pub fn prg_read(&self, offset_addr: usize) -> u8 {
        // we mirror the data on carts that are smaller than 32kb
        self.prg[offset_addr % self.prg.len()]
    }

    pub fn chr_read(&self, offset_addr: usize) -> u8 {
        self.chr[offset_addr % self.chr.len()]
    }

    pub fn chr_write(&mut self, offset_addr: usize, value: u8) {
        if self.chr_is_ram {
            let index = offset_addr % self.chr.len();
            self.chr[index] = value;
        }
    }
}
