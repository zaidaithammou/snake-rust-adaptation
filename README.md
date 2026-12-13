# Snake (Rust + Macroquad)

A classic Snake game written in Rust using [macroquad](https://github.com/not-fl3/macroquad), a simple and easy-to-use game library.

## Features

- Two game modes: **Walls** (edges are lethal) and **Wrap** (exiting one side enters the other)
- Score tracking with gradually increasing speed
- Mode-select screen, game-over screen, and restart via `R` or `Space`
- Pulsing food, gradient snake body, and direction-aware eyes

## Controls

| Key | Action |
| --- | --- |
| Arrow keys / `WASD` | Change direction |
| `1` / `2` | Start in Walls / Wrap mode (on select screen) |
| `R` / `Space` | Return to mode select |

## Requirements

- [Rust](https://rustup.rs/) (edition 2024 toolchain)
- A working OpenGL/display environment ; macroquad opens a native window

## Run

```sh
cargo run
```

## Build

```sh
cargo build --release
```

The release binary is written to `target/release/`.

## Project layout

- `src/main.rs` : the entire game: state (`Game`), fixed-timestep logic, and macroquad rendering
- `Cargo.toml` / `Cargo.lock` — package manifest and locked dependencies
