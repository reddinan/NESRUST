# Project handoff: NES emulator in Rust

## Who and what
- Geo is an experienced developer (Laravel/Vue day to day). He wrote an NES emulator in C years ago and is redoing it in Rust to learn Rust properly. Goals: learn best practices, and make the emulator testable.
- How to work with him: he asked to be taught, not handed finished code. Explain concepts, show small snippets, let him write the bodies. He is terse and direct and wants concise answers. He gets (rightly) frustrated by inconsistency and by premature abstraction. Keep designs simple, stay consistent with decisions below, and say so when you are unsure.
- Environment: Windows, RustRover, rustup with MSVC build tools. Project folder is RustroverProjects\untitled (package still named untitled; renaming it in Cargo.toml to nes_emu is optional). ROMs go in a roms/ folder at the project root (gitignored). Crate added so far: bitflags 2.x. Planned frontend: sdl2 crate (bundled feature needs CMake on Windows). A possible iPad port later would need a Mac with Xcode.

## Current state of the code
- main.rs reads a ROM path from args (with a fallback default), reads the file, checks that it starts with NES\x1A, and prints the PRG size (byte 4, 16 KB units), the CHR size (byte 5, 8 KB units), the header flags, and the mapper number (b7 & 0xF0) | (b6 >> 4).
- A HeaderFlags bitflags type covers byte 6: VERTICAL_MIRROR, BATTERY, TRAINER, FOUR_SCREEN. Mirroring is a separate runtime enum (Horizontal, Vertical, FourScreen), derived Clone and Copy. Header bits convert into it, with FOUR_SCREEN taking priority.
- Test ROM: Super Mario Bros. It is mapper 0 (NROM), has 2x16 KB PRG and 1x8 KB CHR, vertical mirroring, is 40976 bytes, and has the NES 2.0 marker in byte 7 (0x08).
- In progress: cartridge.rs with load_ines. Not yet written: Bus, CPU, PPU, APU.

## Decided design (NROM only for now)
- The cartridge is a trait called Cartridge with cpu_read, cpu_write, ppu_read, ppu_write, mirroring, and irq (default false). The concrete type is Nrom, holding prg, chr, chr_is_ram, and mirroring directly. There is no mapper wrapper, no shared RomData, and no bank tables (Geo rejected those as over-engineering). Add shared structure only when a second mapper appears.
- NROM behavior: cpu_read for $8000..=$FFFF returns prg[(addr - 0x8000) % prg.len()] (the modulo mirrors 16 KB ROMs). Other CPU addresses return 0. CPU writes are ignored. PPU access masks the address with 0x1FFF, and writes only apply if chr_is_ram. If the header's CHR size is 0, allocate 8 KB of CHR RAM.
- load_ines(data: &[u8]) -> Result<Box<dyn Cartridge>, LoadError>, with LoadError variants TooShort, BadMagic, UnsupportedMapper(u8). Check len >= 16, then the magic bytes, then skip the 512-byte trainer if flagged. File I/O stays in main, so parsing is testable with byte arrays. Mappers beyond 0 are out of scope.

## Architecture
- Single-threaded and deterministic. Main loop: poll input once per frame, run cycles = cpu.step(&mut bus) and then catch up the PPU (3 dots per CPU cycle) and the APU until the PPU signals frame-ready, clear the flag, present the framebuffer, then pace to about 60.0988 Hz. Geo prefers the explicit form (fields pub): bus.ppu.run(cycles as u32 * 3, &mut *bus.cart); bus.apu.run(cycles);.
- The Cpu struct holds only registers (a, x, y, s, p, pc). Bus owns ram: [u8; 0x800], ppu, apu, cart: Box<dyn Cartridge>, controllers: [Controller; 2], and dma_stall. The bus is an address router. Bus::read(&mut self) mutates because reads have side effects ($2002, $2007). Bus::peek(&self) is the side-effect-free version for traces and debugging. Routing: $0000-$1FFF RAM (mask 0x7FF), $2000-$3FFF PPU registers (addr & 7), $4000-$401F APU/IO ($4014 OAM DMA, $4016/$4017 controllers), and $4020-$FFFF the cartridge.
- The stack is ordinary RAM at $0100-$01FF with an 8-bit stack pointer that wraps. CPU registers are not memory-mapped.
- The PPU has its own 14-bit address space: $0000-$1FFF CHR via cart.ppu_read, $2000-$2FFF nametables in the PPU's own 2 KB using cart.mirroring(), and $3F00-$3FFF palettes. Mask PPU addresses with 0x3FFF. OAM is separate, reached through $2003/$2004/$4014. The PPU and APU receive &mut dyn Cartridge as an argument. Do NOT pass the whole bus into a field of the bus (borrow conflict), and don't store back-references. The APU belongs to the bus, not the Cpu struct.
- Interrupts are polled between instructions: NMI (vector $FFFA, edge-triggered, set by the PPU at vblank), reset ($FFFC), IRQ/BRK ($FFFE, level-triggered, masked by the I flag). The cycles returned by step must include interrupt service (7) and OAM DMA stalls (513 or 514).
- CPU design: a 256-entry opcode table (operation, addressing mode, base cycles, page-penalty flag). Addressing-mode resolution is separate from the operations. Page-cross +1 applies to reads only (stores are always full cost), and branches add +1 or +2. Details to get right: decimal mode is ignored on the 2A03, B flag only exists in pushed copies of P, and the JMP indirect page-wrap bug.
- Sprite 0 hit lives in PPU status bit 6, set during rendering and cleared at pre-render, not on a $2002 read. A frame is 341 dots x 262 scanlines. A scanline-based PPU first is acceptable.
- Input: controllers hold a Buttons bitflags value (A, B, Select, Start, Up, Down, Left, Right, in that bit order) plus a shift register and strobe. The frontend sets the state once per frame.
- The frontend (SDL2 window, input, audio) is its own module. The core never calls SDL, so it can run headless in tests.

## Testing plan
- Pure ALU and flag functions get unit tests. Parse tests use hand-built header byte arrays.
- nestest.nes: run in automation mode (PC starts at $C000) and diff the trace against its known-good log. Then Blargg's test ROMs, and possibly the TomHarte single-step tests (verify they apply to the NES CPU).
- Optional: a Memory trait implemented by the real Bus and a flat 64 KB test memory, so CPU tests need no devices.

## Next steps
1. Finish Nrom and load_ines, then Bus::new(cart).
2. Check that bus.read(0xFFFC) and bus.read(0xFFFD) return the reset vector of the Mario ROM.
3. CPU registers, the opcode table, then step and test against nestest.
4. PPU, then the SDL frontend, then APU.

## Corrections to earlier advice (so you don't repeat them)
- const Bus for reads is wrong, since NES reads mutate. Use &mut self plus a separate peek.
- An opaque (private-field) Cpu conflicts with the testing goals, so keep the fields visible or use in-file tests.
- The APU is physically in the 2A03 with the CPU, but it should still be modeled as a separate device behind the Bus.
- Naming follows Rust style (snake_case functions, UpperCamelCase types).