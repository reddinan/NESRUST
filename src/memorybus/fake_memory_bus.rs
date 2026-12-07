use super::MemoryBus;

// A MemoryBus for tests: 64 KB of plain memory with no mirroring, PPU or cartridge.
// Every address reads and writes straight into `mem`, so tests can set up
// exactly the bytes they need (e.g. a reset vector) and inspect what was written.
#[derive(Debug)]
pub struct FakeMemoryBus {
    pub mem: Vec<u8>,
}

impl FakeMemoryBus {
    pub fn new() -> Self {
        FakeMemoryBus { mem: vec![0; 0x10000] }
    }
}

impl MemoryBus for FakeMemoryBus {
    fn read(&mut self, addr: u16) -> u8 {
        self.mem[addr as usize]
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.mem[addr as usize] = value;
    }
}
