# Bevy Test Project

A simple Bevy project with WebAssembly support.

## Live Demo

Try it out: [https://tomok.github.io/bevy-ai-test/](https://tomok.github.io/bevy-ai-test/)

## Development Setup

This project uses Nix for development environment management.

### Prerequisites

- Nix with flakes enabled

### Getting Started

1. Enter the development shell:
   ```bash
   nix develop
   ```

2. Run the native version:
   ```bash
   cargo run
   ```

## WebAssembly Build

### Using the Build Script (Recommended)

The project includes a `build_wasm.sh` script that handles WASM compilation and binding generation:

1. Build for WASM:
   ```bash
   ./build_wasm.sh
   ```

2. Serve the application:
   ```bash
   cd pkg
   python -m http.server 8000
   ```

3. Open your browser to `http://localhost:8000`

### Using cargo run (May have version conflicts)

```bash
cargo run --target wasm32-unknown-unknown
```

Note: This may fail due to wasm-bindgen version mismatches between the compiled binary and the runner.

## Project Structure

- `src/main.rs` - Main application code
- `build_wasm.sh` - WASM build script
- `flake.nix` - Nix development environment
- `Cargo.toml` - Rust project configuration with WASM-specific dependencies

## WASM Dependencies

The project uses pinned versions for WASM compatibility:
- `wasm-bindgen = "=0.2.100"`
- `web-sys = "0.3.74"`
- `js-sys = "0.3.74"`

These versions are matched with the `wasm-bindgen-cli` version in the Nix environment to avoid binding format conflicts.