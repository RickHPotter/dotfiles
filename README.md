# Omarchy Dotfiles

Rust-based dotfiles installer for **Omarchy** (Arch Linux) with both an interactive **TUI** and **CLI** flags.

## Prerequisites

- Omarchy (Arch Linux) with `mise` (preinstalled)
- Rust toolchain (if building from source: `mise use -g rust@latest`)

## Build

```bash
cargo build --release
```

The single executable is generated at `./target/release/dotfiles`.

## Usage

Run without arguments to open the interactive TUI:

```bash
./target/release/dotfiles
```

Or use CLI flags directly:

```bash
# List all available tasks
./target/release/dotfiles --list

# Preview commands without making changes
./target/release/dotfiles --all --dry-run

# Run everything except Neovim setup (with optional exclusions)
./target/release/dotfiles --except-neovim [--no-postgres --no-fonts --no-git --no-touchcursor --no-nvm]

# Run only Neovim (HazyVim + LSP tooling)
./target/release/dotfiles --only-neovim

# Run individual tasks
./target/release/dotfiles --bash --tmux --mise --nvm
```

After running `--tmux`, start `tmux` and press `Ctrl-A` + `I` to install TPM plugins.
