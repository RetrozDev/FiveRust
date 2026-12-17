# CLI Tool

The FiveRust CLI (`fiverust`) is your primary tool for creating, building, and managing FiveRust resources and servers.

## Installation

```bash
# Via cargo (recommended)
cargo install fiverust-cli

# Or download binary from releases
# https://github.com/RetrozDev/FiveRust/releases
```

## Quick Start

```bash
# Create new resource
fiverust new my-resource --template lua

# Build resource
fiverust build

# Start development server
fiverust dev

# Deploy to server
fiverust deploy --server production
```

## Commands

| Command | Description |
|---------|-------------|
| `new` | Create new resource/project |
| `build` | Build resource for production |
| `dev` | Start dev server with hot reload |
| `deploy` | Deploy to remote server |
| `run` | Run resource locally |
| `test` | Run tests |
| `lint` | Check code style |
| `doctor` | Diagnose environment |

## Templates

```bash
# List available templates
fiverust new --list-templates

# Available: lua, javascript, rust, csharp, empty
```

## Configuration

CLI config: `~/.config/fiverust/config.toml`

```toml
[default]
template = "lua"
target = "dev"

[servers.dev]
host = "localhost"
port = 30120
```

## Sections

- [Commands](commands.md) ??? Full command reference
- [Templates](templates.md) ??? Project templates
- [Configuration](configuration.md) ??? Config file options

