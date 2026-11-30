# rust-vim

A Vim-compatible editor written in Rust. See `docs/design.md` for the design and `docs/known-differences.md` for known differences from Vim.

## Build

```sh
# Debug build (target/debug/rust-vim)
cargo build -p rust-vim --locked

# Release build (target/release/rust-vim)
cargo build --release -p rust-vim --locked

# Include syntax highlighting, LSP, and Lua
cargo build --release -p rust-vim --features syntax,lsp,lua --locked
```

The default build includes no extensions. Select any combination of `syntax`, `lsp`, and `lua` with `--features`.

## Install

```sh
# Install to ~/.cargo/bin/rust-vim
cargo install --path crates/rust-vim --locked

# Install with extensions
cargo install --path crates/rust-vim --locked --features syntax,lsp,lua

# Uninstall
cargo uninstall rust-vim
```

If `~/.cargo/bin` is on your `PATH`, run `rust-vim <file>`. To change the installation directory, pass `--root <dir>` (the executable goes in `<dir>/bin`).
