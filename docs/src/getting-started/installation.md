# Installation

Install the FiveRust CLI tool and set up your development environment.

## Install FiveRust CLI

### Via Cargo (Recommended)

```bash
cargo install fiverust-cli --locked
```

This installs the `fiverust` command globally. Verify installation:

```bash
fiverust --version
# fiverust-cli 0.1.0
```

### From Source

```bash
git clone https://github.com/RetrozDev/FiveRust.git
cd fiverust
cargo install --path cli --locked
```

### Pre-built Binaries

Download from [GitHub Releases](https://github.com/RetrozDev/FiveRust/releases):

| Platform | File |
|----------|------|
| Linux x86_64 | `fiverust-cli-x86_64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `fiverust-cli-x86_64-pc-windows-msvc.zip` |

Extract and add to your `PATH`.

## Install Rust Toolchain

FiveRust requires Rust 1.75+. If you don't have Rust installed:

```bash
# Install rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Install required toolchain
rustup install 1.75
rustup default 1.75
rustup component add rustfmt clippy
```

## System Dependencies

### Linux

```bash
# Ubuntu/Debian
sudo apt update && sudo apt install -y \
  build-essential cmake pkg-config libssl-dev \
  libx11-dev libxcb-dev libwayland-dev \
  libasound2-dev libpulse-dev libudev-dev \
  clang lld mold

# Fedora
sudo dnf install -y \
  gcc-c++ cmake pkgconfig openssl-devel \
  libX11-devel libxcb-devel wayland-devel \
  alsa-lib-devel pulseaudio-libs-devel systemd-devel \
  clang lld mold
```

### Windows

1. Install **Visual Studio 2022** with:
   - "Desktop development with C++" workload
   - Windows 10 SDK (10.0.22621.0+)
   - C++ CMake tools for Windows

2. Install **LLVM/Clang** (optional, for faster builds):
   ```powershell
   winget install LLVM.LLVM
   ```

3. Enable **Developer Mode**:
   Settings ??? Privacy & Security ??? For developers ??? Developer Mode

## Verify Installation

```bash
# Check CLI
fiverust doctor

# Expected output:
# ??? Rust toolchain: 1.75.0
# ??? Cargo: 1.75.0
# ??? Target: x86_64-pc-windows-msvc / x86_64-unknown-linux-gnu
# ??? System deps: OK
# ??? GTA V: Found (Steam)
```

## Shell Completion

```bash
# Bash
fiverust completions bash > /etc/bash_completion.d/fiverust

# Zsh
fiverust completions zsh > ~/.zfunc/_fiverust

# Fish
fiverust completions fish > ~/.config/fish/completions/fiverust.fish

# PowerShell
fiverust completions powershell > fiverust.ps1
```

## Docker (Alternative)

```bash
# Pull the development image
docker pull ghcr.io/retrozdev/fiverust-dev:latest

# Run with your project mounted
docker run -it --rm \
  -v $(pwd):/workspace \
  -w /workspace \
  ghcr.io/retrozdev/fiverust-dev:latest \
  fiverust --help
```

## Troubleshooting

### `linker 'link.exe' not found` (Windows)

Install Visual Studio with C++ workload, or use `lld-link`:

```bash
# Add to Cargo config
echo '[target.x86_64-pc-windows-msvc]' >> ~/.cargo/config.toml
echo 'linker = "lld-link"' >> ~/.cargo/config.toml
```

### `cc` not found (Linux)

```bash
sudo apt install build-essential  # Ubuntu/Debian
sudo dnf install gcc gcc-c++      # Fedora
```

### Permission denied on Linux

```bash
# Add user to docker group if using Docker
sudo usermod -aG docker $USER
newgrp docker
```

### GTA V not detected

Ensure GTA V is installed and launched at least once. FiveRust detects:
- Steam: `~/.steam/steam/steamapps/common/Grand Theft Auto V`
- Epic: `~/Games/Grand Theft Auto V`
- Rockstar: `~/Rockstar Games/Grand Theft Auto V`

Set custom path:
```bash
export FIVERRUST_GTA_PATH="/custom/path/to/GTA V"
```

## Next Steps

Continue to [Quick Start](./quick-start.md) to create your first FiveRust project.

