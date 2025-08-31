# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Tetris game implementation built with Rust, designed to run on multiple platforms including WebAssembly. The project uses Macroquad as the game framework.

## Common Commands

```bash
# Build the project
cargo build

# Run the game locally
cargo run

# Build for release
cargo build --release

# Build for WebAssembly
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test

# Check code formatting
cargo fmt --check

# Run clippy linter
cargo clippy

# Format code
cargo fmt
```

## Dependencies

The project is set up to use:
- **Macroquad**: Cross-platform game engine for Rust
- **WebAssembly target**: For web deployment

When adding Macroquad dependency, use:
```toml
[dependencies]
macroquad = "0.4"
```

## Architecture

The game follows a typical game loop architecture:
- **main.rs**: Entry point and main game loop
- Game state management for Tetris pieces, board, and scoring
- Rendering system using Macroquad's graphics primitives
- Input handling for player controls

## WebAssembly Deployment

To build for web deployment:
1. Install the WebAssembly target: `rustup target add wasm32-unknown-unknown`
2. Build: `cargo build --target wasm32-unknown-unknown --release`
3. The output will be in `target/wasm32-unknown-unknown/release/`

## Development Notes

- Use `cargo run` for local development and testing
- The game window and rendering are handled by Macroquad
- Game logic should be separated from rendering for better maintainability
- Consider frame-rate independent game timing for smooth gameplay