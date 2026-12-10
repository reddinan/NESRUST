# NESRUST

A NES emulator written in Rust.

This is **not a vibe-coded project**. I'm writing it by hand, for fun, to learn how to write Rust.

It is for **educational purposes only**.

## Running

No ROMs are included in this repository. To run it, either:

- pass the path to a ROM on the command line:

  ```
  cargo run -- path/to/game.nes
  ```

- or put a ROM named `mario.nes` in the `roms` folder in the root of the project (`roms/mario.nes`) and run `cargo run`. That is the default when no path is given. The file is listed in `.gitignore`, so it won't be committed.
