# NESRUST

A NES emulator written in Rust.

A non a vibe-coded project, for fun, to learn how to write Rust.

It is for educational purposes only.

## Running

No ROMs are included in this repository. To run it, either:

- pass the path to a ROM on the command line:

  ```
  cargo run -- path/to/game.nes
  ```

- or put a ROM named `mario.nes` (aka the 1985 super mario bros) in the `roms` folder in the root of the project (`roms/mario.nes`) and run `cargo run`. That is the default when no path is given to make development easier. The file is listed in `.gitignore`, so it doesn't get committed to the repository so you will have to supply your own copy.

- currently the emulator only supports NROM cartridge mappers but once I have that working i'll add support for other mappers such as MMC1/3
