mod cartridge;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "roms/mario.nes".to_string());

    let bytes = std::fs::read(&path).expect("could not read {path}");
    let mapper = cartridge::load_ines(&bytes);


    println!("Loading {path}");
    println!();

    println!("***** Rom Info");
    let cart = mapper.unwrap();
    let rom = cart.rom_data();
    println!("PRG ROM: {} x 16 KB = {} bytes", rom.prg_num_banks, rom.prg_size);

    println!("CHR ROM: {} x 8 KB = {} bytes",  rom.chr_num_banks, rom.chr_size);

    println!("{} bytes total rom data", rom.chr_size + rom.prg_size);
    println!();


    println!("***** Header Flags");
    println!("{:?}", rom.flags);
    println!();

    println!("***** Mapper Info");
    println!("Mapper Type: {}", cart.name());
}



// use crate::apu::Apu;
// use crate::mapper::Mapper;
// use crate::ppu::Ppu;
//
// const RAM_SIZE: usize = 0x800;
//
// pub struct Bus {
//     ram: [u8; RAM_SIZE],
//     ppu: Ppu,
//     apu: Apu,
//     mapper: Box<dyn Mapper>,
//     dma_stall: u16,
// }
//
// impl Bus {
//     pub fn new(mapper: Box<dyn Mapper>) -> Self {
//         Bus {
//             ram: [0; RAM_SIZE],
//             ppu: Ppu::new(),
//             apu: Apu::new(),
//             mapper,
//             dma_stall: 0,
//         }
//     }
//
//     pub fn read(&mut self, addr: u16) -> u8 {
//         match addr {
//             0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)],
//             0x2000..=0x3FFF => self.ppu.read_reg((addr & 7) as u8, &mut *self.mapper),
//             0x4000..=0x401F => todo!(),   // APU status, controllers at $4016/$4017
//             _ => self.mapper.cpu_read(addr),
//         }
//     }
//
//     pub fn write(&mut self, addr: u16, value: u8) {
//         match addr {
//             0x0000..=0x1FFF => self.ram[addr as usize & (RAM_SIZE - 1)] = value,
//             0x2000..=0x3FFF => self.ppu.write_reg((addr & 7) as u8, value, &mut *self.mapper),
//             0x4014 => todo!(),            // OAM DMA, sets self.dma_stall
//             0x4000..=0x401F => todo!(),   // APU registers, controller strobe
//             _ => self.mapper.cpu_write(addr, value),
//         }
//     }
// }