use crate::cartridge::Cartridge;
use crate::cpu::{NesCPU, CPU};
use crate::memorybus::{MemoryBus, NintendoBus};

mod cartridge;
mod memorybus;
mod cpu;
mod ppu;

fn main() {
    // Loads a rom file that is passed in on the command line or if one is not present, uses the
    // super mario bros rom that is in the file system. Note that this is for education only
    // do not distribute the rom file and if you enjoy the game buy it.
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "roms/mario.nes".to_string());
    let bytes = std::fs::read(&path).expect(&format!("could not read {}",path));
    let cartridge = cartridge::load_ines(&bytes).expect(&format!("Could not load {}", path));

    // Print information about this rom to the console. Not necessary but I used this to learn
    // the difference between a Box and a dyn. If you use a box here the program won't
    // compile because you no longer own the cartridge, print_rom_info does
    print_rom_information(&path, &*cartridge);

    // Instantiates an object that represents the memory bus that connects the CPU to
    // the rest of the system hardware. We have a MemoryBus insterface with defined
    // read and write methods so that we can stub this in tests making
    // unit tests for the cpu easy to make
    let mut bus = NintendoBus::new(cartridge);

    // Instantiates the CPU that we will run our games on then immediately resets it to
    // initialize the internal registers using the reset vector from the game cartridge
    let mut cpu = NesCPU::new();
    cpu.reset(&mut bus);

    let mut i = 0;
    while(i < 20) {
        cpu.step(&mut bus);
        println!("{:?}", cpu);
        i = i+1;
    }
    bus.request_nmi();
    while(i < 4000) {
        cpu.step(&mut bus);
        println!("{:?}", cpu);
        i = i+1;
    }
    
    println!("bye");
}

fn print_rom_information(path: &str, cartridge: &dyn Cartridge) {
    println!("Loading {path}");
    println!();

    println!("***** Rom Info");
    let rom = cartridge.rom_data();
    println!(
        "PRG ROM: {} x 16 KB = {} bytes",
        rom.prg_num_banks, rom.prg_size
    );

    println!(
        "CHR ROM: {} x 8 KB = {} bytes",
        rom.chr_num_banks, rom.chr_size
    );

    println!("{} bytes total rom data", rom.chr_size + rom.prg_size);
    println!();

    println!("***** Header Flags");
    println!("{:?}", rom.flags);
    println!();

    println!("***** Mapper Info");
    println!("Mapper Type: {}", cartridge.name());
}
