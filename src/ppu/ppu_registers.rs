use crate::cartridge::Cartridge;

#[derive(Debug)]
pub struct PpuRegisters {
    pub ppu_control_1: u8,
    pub ppu_control_2: u8,
    pub ppu_status: u8,
    pub spr_ram_addr: u8,
    pub spr_ram_io: u8,
    // 0x2005 and 0x2006 are wired to the same address that requires two writes to
    // set the number. 2006 treats the write as an address (high then low)
    // 2005 treats the write as a tile offset. Typically you would use
    // 2006 during vblank and then set the register back to a
    // scroll position before it ends
    pub vram_addr_or_scroll: u16,
    pub vram_io: u8,

    // toggles whether we are writing the high or low bit of vram addr
    addr_write_high_bit: bool,

    // controls how much we scroll the tile in the x position
    scroll_fine_x: u8,
}

impl PpuRegisters {
    pub fn new() -> Self {
        PpuRegisters {
            ppu_control_1: 0,
            ppu_control_2: 0,
            ppu_status: 0,
            spr_ram_addr: 0,
            spr_ram_io: 0,
            vram_addr_or_scroll: 0,
            vram_io: 0,
            // toggles back and forth between lo and hi bit as you write the ppu address registers
            addr_write_high_bit: true,
            // scrolls the individual tiles within a tile. you could techincally show multiple tiles
            scroll_fine_x: 0,
        }
    }

    pub fn read(&mut self, addr: u16, cart: &mut dyn Cartridge) -> u8 {
        // // io is mirrored every 8 bytes from 0x2000 to 0x3FFF
        let offset = addr % 8;

        // only some of the registers are readable
        match offset {
            2 => {
                self.addr_write_high_bit = true;

                let retval = self.ppu_status;

                // the vblank bit is cleared when you read this register
                self.ppu_status = self.ppu_status & 0x7F;

                retval
            },
            7 => self.vram_io,
            _ => {
                debug_assert!(false, "Attempting to read write only ppu register: {offset}");
                0
            }
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        // // io is mirrored every 8 bytes from 0x2000 to 0x3FFF
        let offset = addr % 8;

        println!("Writing to ppu register {} => {}", offset, value);

        match offset {
            0 => {
                // the first two bits go into the scroll register bits 10 and 11
                self.ppu_control_1 = value;
                self.vram_addr_or_scroll &= !0x0C00;
                self.vram_addr_or_scroll |= ((value & 3) as u16) << 10;
            },
            1 => self.ppu_control_2 = value,
            2 => println!("Warning Attempting to write read only ppu status register: {offset}"),
            3 => self.spr_ram_addr = value,
            4 => self.spr_ram_io = value,
            // if you write to 2005 you are writing a scroll position
            // even though its the same memory as 0x2006.
            // first write  (X):  byte bits 7-3 → register bits 4-0
            //                    byte bits 2-0 → fine X (separate)
            //
            // second write (Y):  byte bits 7-3 → register bits 9-5
            //                    byte bits 2-0 → register bits 14-12
            5 => {
                // remove the fine x bits from the value
                let mut scroll: u16 = (value >> 3) as u16;

                // if toggle is high you are writing coarse x
                if(self.addr_write_high_bit) {
                    self.scroll_fine_x = value & 7;
                    // clear bits 0-4 so we can replace with the new value
                    self.vram_addr_or_scroll &= !0x001F;
                    self.vram_addr_or_scroll |= (value >> 3) as u16;
                } else {
                    // second write: Y scroll
                    self.vram_addr_or_scroll &= !0x73E0;                       // clear bits 5-9 and 12-14
                    self.vram_addr_or_scroll |= ((value >> 3) as u16) << 5;    // coarse Y
                    self.vram_addr_or_scroll |= ((value & 7) as u16) << 12;    // fine Y
                }
                self.addr_write_high_bit = !self.addr_write_high_bit;
            }

            // if you write to 2006 you are writing an address in vram even though its the same
            // memory as 2005.
            6 => {
                // we replace either the high or the low bit depending on the addr write latch
                let mut bigvalue: u16 = value as u16;
                if(self.addr_write_high_bit) {
                    // 14 bit address space so mask the top two numbers
                    bigvalue = (bigvalue & 0x3F) << 8;
                    self.vram_addr_or_scroll = self.vram_addr_or_scroll & 0x00FF;
                }
                else {
                    self.vram_addr_or_scroll = self.vram_addr_or_scroll & 0xFF00;
                }

                self.vram_addr_or_scroll = self.vram_addr_or_scroll | bigvalue;
                self.addr_write_high_bit = !self.addr_write_high_bit;
            },
            // 0x2007 writes to a register that then writes to ppu memory at the vram address that
            // you set in 0x2006
            7 => {
                self.vram_io = value;

                println!("we should be writing memory to ppu but we havent implemented yet");

                // if bit 2 of $2000 is set then we increment the vram address by 32
                let mut increment = 1;
                if((self.ppu_control_1 & 4) > 0) {
                    increment = 0x20;
                }
                // there is only 14 address bits so we need to mask the last two
                self.vram_addr_or_scroll = self.vram_addr_or_scroll.wrapping_add(increment) & 0x3FFF;
            },
            _ => unreachable!(),
        }
    }
}