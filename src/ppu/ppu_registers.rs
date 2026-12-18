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
    
    pub(super) fn set_vblank(&mut self)   { self.ppu_status |= 0x80; }
    pub(super) fn clear_vblank(&mut self) { self.ppu_status &= 0x7F; }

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

        match offset {
            0 => {
                // the first two bits go into the scroll register bits 10 and 11
                self.ppu_control_1 = value;
                self.vram_addr_or_scroll &= !0x0C00;
                self.vram_addr_or_scroll |= ((value & 3) as u16) << 10;

                println!("[PPU WRITE $2000 PPUCTRL] value=${:02X} nmi={} sprite_size={} bg_pattern=${:04X} sprite_pattern=${:04X} vram_inc={} nametable={}",
                         value,
                         value & 0x80 != 0,
                         if value & 0x20 != 0 { "8x16" } else { "8x8" },
                         if value & 0x10 != 0 { 0x1000 } else { 0x0000 },
                         if value & 0x08 != 0 { 0x1000 } else { 0x0000 },
                         if value & 0x04 != 0 { 32 } else { 1 },
                         value & 3);
            },
            1 => {
                self.ppu_control_2 = value;

                println!("[PPU WRITE $2001 PPUMASK] value=${:02X} show_bg={} show_sprites={} left8_bg={} left8_sprites={} greyscale={}",
                         value,
                         value & 0x08 != 0,
                         value & 0x10 != 0,
                         value & 0x02 != 0,
                         value & 0x04 != 0,
                         value & 0x01 != 0);
            },
            2 => println!("Warning Attempting to write read only ppu status register: {offset}"),
            3 => {
                self.spr_ram_addr = value;
                println!("[PPU WRITE $2003 OAMADDR] sprite {} byte {}", value >> 2, value & 3);
            },
            4 => {
                self.spr_ram_io = value;
                println!("[PPU WRITE $2004 OAMDATA] ${:02X} => sprite {} byte {}",
                         value, self.spr_ram_addr >> 2, self.spr_ram_addr & 3);
            },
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

                    println!("[PPU WRITE $2005 PPUSCROLL X] scroll_x = {} px (coarse tile {}, fine {})",
                             value, value >> 3, value & 7);
                } else {
                    // second write: Y scroll
                    self.vram_addr_or_scroll &= !0x73E0;                       // clear bits 5-9 and 12-14
                    self.vram_addr_or_scroll |= ((value >> 3) as u16) << 5;    // coarse Y
                    self.vram_addr_or_scroll |= ((value & 7) as u16) << 12;    // fine Y
                    println!("[PPU WRITE $2005 PPUSCROLL Y] scroll_y = {} px (coarse tile {}, fine {})",
                             value, value >> 3, value & 7);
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

                let half = if self.addr_write_high_bit { "high" } else { "low" };
                println!("[PPU WRITE $2006 PPUADDR {}] value=${:02X} => vram address now ${:04X}",
                         half, value, self.vram_addr_or_scroll);
                self.addr_write_high_bit = !self.addr_write_high_bit;
            },
            // 0x2007 writes to a register that then writes to ppu memory at the vram address that
            // you set in 0x2006
            7 => {
                self.vram_io = value;


                // if bit 2 of $2000 is set then we increment the vram address by 32
                let mut increment = 1;
                if((self.ppu_control_1 & 4) > 0) {
                    increment = 0x20;
                }

                println!("[PPU WRITE $2007 PPUDATA] value=${:02X} => vram ${:04X} ({}), then address += {}",
                         value, self.vram_addr_or_scroll,
                         vram_region(self.vram_addr_or_scroll), increment);
                // there is only 14 address bits so we need to mask the last two
                self.vram_addr_or_scroll = self.vram_addr_or_scroll.wrapping_add(increment) & 0x3FFF;
            },
            _ => unreachable!(),
        }
    }
}

fn vram_region(addr: u16) -> &'static str {
    match addr & 0x3FFF {
        0x0000..=0x1FFF => "pattern table",
        0x2000..=0x2FFF => "nametable",
        0x3000..=0x3EFF => "nametable mirror",
        _ => "palette",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cartridge::load_ines;

    // a minimal NROM cartridge: one 16 KB PRG bank and no CHR ROM
    fn test_cartridge() -> Box<dyn Cartridge> {
        let mut rom = vec![0u8; 16 + 16 * 1024];
        rom[0..4].copy_from_slice(b"NES\x1A");
        rom[4] = 1;
        load_ines(&rom).unwrap()
    }

    #[test]
    fn registers_are_mirrored_every_8_bytes() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2008, 0x80); // a mirror of $2000

        assert_eq!(regs.ppu_control_1, 0x80);
    }

    #[test]
    fn the_last_mirror_reaches_2006() {
        let mut regs = PpuRegisters::new();

        regs.write(0x3FFE, 0x21); // a mirror of $2006
        regs.write(0x3FFE, 0x08);

        assert_eq!(regs.vram_addr_or_scroll, 0x2108);
    }

    #[test]
    fn reading_2002_returns_the_status_then_clears_vblank() {
        let mut regs = PpuRegisters::new();
        let mut cart = test_cartridge();
        regs.ppu_status = 0xE0;

        let first = regs.read(0x2002, &mut *cart);
        let second = regs.read(0x2002, &mut *cart);

        assert_eq!(first, 0xE0);
        assert_eq!(second, 0x60); // bit 7 cleared, the others kept
    }

    #[test]
    fn reading_2002_resets_the_write_toggle() {
        let mut regs = PpuRegisters::new();
        let mut cart = test_cartridge();
        regs.write(0x2006, 0x21); // the toggle now expects the low byte

        regs.read(0x2002, &mut *cart);

        // after the reset these two writes are a fresh high byte then low byte
        regs.write(0x2006, 0x3F);
        regs.write(0x2006, 0x00);
        assert_eq!(regs.vram_addr_or_scroll, 0x3F00);
    }

    #[test]
    fn writing_2002_does_not_change_the_status() {
        let mut regs = PpuRegisters::new();
        regs.ppu_status = 0x80;

        regs.write(0x2002, 0x00);

        assert_eq!(regs.ppu_status, 0x80);
    }

    #[test]
    fn writing_2000_stores_the_whole_byte() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2000, 0b1001_0110);

        assert_eq!(regs.ppu_control_1, 0b1001_0110);
    }

    #[test]
    fn writing_2000_puts_the_nametable_bits_in_bits_10_and_11() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2000, 0x03);

        assert_eq!(regs.vram_addr_or_scroll, 0x0C00);
    }

    #[test]
    fn writing_2000_replaces_old_nametable_bits_and_keeps_the_rest() {
        let mut regs = PpuRegisters::new();
        regs.vram_addr_or_scroll = 0x0FFF;

        regs.write(0x2000, 0x01); // nametable 1: bit 10 set, bit 11 clear

        assert_eq!(regs.vram_addr_or_scroll, 0x07FF);
    }

    #[test]
    fn two_writes_to_2006_build_the_address() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2006, 0x12);
        regs.write(0x2006, 0x34);

        assert_eq!(regs.vram_addr_or_scroll, 0x1234);
    }

    #[test]
    fn the_first_2006_write_ignores_the_top_two_bits() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2006, 0xFF);
        regs.write(0x2006, 0x00);

        assert_eq!(regs.vram_addr_or_scroll, 0x3F00);
    }

    #[test]
    fn the_first_2005_write_sets_coarse_x_and_fine_x() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2005, 83); // 83 = 10 tiles + 3 pixels

        assert_eq!(regs.vram_addr_or_scroll, 10);
        assert_eq!(regs.scroll_fine_x, 3);
    }

    #[test]
    fn the_second_2005_write_sets_coarse_y_and_fine_y() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2005, 83);
        regs.write(0x2005, 20); // 20 = 2 tiles + 4 pixels

        // coarse X 10 in bits 0-4, coarse Y 2 in bits 5-9, fine Y 4 in bits 12-14
        assert_eq!(regs.vram_addr_or_scroll, 10 | (2 << 5) | (4 << 12));
        assert_eq!(regs.scroll_fine_x, 3); // the Y write leaves fine X alone
    }

    #[test]
    fn writes_to_2005_and_2006_share_the_toggle() {
        let mut regs = PpuRegisters::new();

        regs.write(0x2005, 0x00); // first write
        regs.write(0x2006, 0x34); // so this is the second: the low byte

        assert_eq!(regs.vram_addr_or_scroll, 0x0034);
    }

    #[test]
    fn writing_2007_increments_the_address_by_1() {
        let mut regs = PpuRegisters::new();
        regs.write(0x2006, 0x20);
        regs.write(0x2006, 0x00);

        regs.write(0x2007, 0xAA);

        assert_eq!(regs.vram_addr_or_scroll, 0x2001);
    }

    #[test]
    fn writing_2007_increments_the_address_by_32_when_2000_bit_2_is_set() {
        let mut regs = PpuRegisters::new();
        regs.write(0x2000, 0x04);
        regs.write(0x2006, 0x20);
        regs.write(0x2006, 0x00);

        regs.write(0x2007, 0xAA);

        assert_eq!(regs.vram_addr_or_scroll, 0x2020);
    }

    #[test]
    fn the_address_wraps_after_3fff() {
        let mut regs = PpuRegisters::new();
        regs.write(0x2006, 0x3F);
        regs.write(0x2006, 0xFF);

        regs.write(0x2007, 0xAA);

        assert_eq!(regs.vram_addr_or_scroll, 0x0000);
    }
}