# FiveRust

> **FiveM-compatible multiplayer platform for GTA V written entirely in Rust.**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-lightgrey.svg)](https://github.com/RetrozDev/FiveRust)
[![Build Status](https://img.shields.io/github/actions/workflow/status/RetrozDev/FiveRust/ci.yml?branch=main)](https://github.com/RetrozDev/FiveRust/actions)

## Overview

FiveRust is a **complete drop-in replacement for FiveM** (FXServer + client) built from the ground up in Rust. It provides a modern, type-safe, high-performance foundation for GTA V multiplayer servers with full FiveM resource compatibility.

### Why FiveRust?

| Feature | FiveM | FiveRust |
|---------|-------|----------|
| **Language** | C++/C#/Lua | **Rust** |
| **Memory Safety** | Manual | **Guaranteed** |
| **Concurrency** | Thread-per-request | **Async/await** |
| **Performance** | Good | **Excellent** |
| **Type Safety** | Partial | **Full** |
| **Hot Reload** | Limited | **Full** |
| **Observability** | Basic | **Built-in** |
| **Extensibility** | Plugins | **Native Rust** |

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        FIVERUST PLATFORM                        │
├─────────────────────────────────────────────────────────────────┤
│  server-core      │  client-core      │  resource-system       │
│  ─────────────    │  ─────────────    │  ─────────────────     │
│  • Resource Mgr   │  • DLL Injection  │  • Manifest parsing    │
│  • Event Bus      │  • Native Hooking │  • Lifecycle mgmt      │
│  • Scripting RT   │  • Memory Scanner │  • Dependency resol.   │
│  • Networking     │  • NUI (CEF)      │  • Hot reload          │
│  • Metrics        │  • Streaming      │  • Asset streaming     │
└─────────────────────────────────────────────────────────────────┘
                              │
                    ┌─────────┴─────────┐
                    ▼                   ▼
            ┌───────────────┐   ┌───────────────┐
            │  networking   │   │ scripting     │
            │  ───────────  │   │  ───────────  │
            │  • RakNet     │   │  • Lua/Luau   │
            │  • Entity Sync│   │  • JavaScript │
            │  • RPC        │   │  • Rust SDK   │
            │  • Voice      │   │  • C# support │
            │  • Encryption │   │               │
            └───────────────┘   └───────────────┘
                              │
                    ┌─────────┴─────────┐
                    ▼                   ▼
            ┌───────────────┐   ┌───────────────┐
            │   rust-sdk    │   │     cli       │
            │  ───────────  │   │  ───────────  │
            │  • Macros     │   │  • fiverust   │
            │  • ECS        │   │    new        │
            │  • Async      │   │    build      │
            │  • NUI Bridge │   │    dev        │
            │  • Database   │   │    run        │
            └───────────────┘   │    package    │
                                │    publish    │
                                └───────────────┘
```

## Quick Start

### Prerequisites

- **Rust 1.75+** (via [rustup](https://rustup.rs))
- **GTA V** (Steam/Epic/Rockstar Launcher) on Windows
- **Protocol Buffers** (`protoc`) for networking
- **Node.js 20+** for NUI development

### Installation

```bash
# Install CLI
cargo install fiverust-cli

# Or build from source
git clone https://github.com/RetrozDev/FiveRust
cd FiveRust
cargo install --path cli
```

### Create Your First Resource

```bash
# Create a new resource from template
fiverust new my-resource --template resource

# Or a full gamemode
fiverust new my-gamemode --template gamemode

# Or a shared library
fiverust new my-lib --template library
```

### Project Structure

```
my-resource/
├── fxmanifest.lua      # FiveM-compatible manifest
├── resource.toml       # FiveRust native manifest
├── client/
│   ├── main.lua        # Client entry point
│   └── nui.ts          # NUI (TypeScript)
├── server/
│   ├── main.lua        # Server entry point
│   └── database.rs     # Rust server logic
├── shared/
│   ├── config.lua      # Shared config
│   └── utils.lua       # Shared utilities
├── ui/
│   ├── index.html      # NUI HTML
│   ├── styles.css      # NUI styles
│   └── app.js          # NUI app
├── config/
│   └── config.lua      # ConVars
├── data/
│   ├── handling.meta   # Vehicle handling
│   └── vehicles.meta   # Vehicle metadata
└── tests/
    ├── test_client.lua
    └── test_server.lua
```

### Development Workflow

```bash
# Start dev server with hot reload
cd my-resource
fiverust dev

# Build for production
fiverust build --release

# Package for distribution
fiverust package --format zip

# Publish to registry
fiverust publish --registry https://registry.fiverust.dev
```

## FiveRust CLI

```bash
# Project management
fiverust new <name> [--template resource|gamemode|library]
fiverust build [--profile release|dev] [--target <triple>]
fiverust dev [--port 30120] [--hot-reload]
fiverust run [--config server.toml]

# Resource management
fiverust resource list
fiverust resource enable <name>
fiverust resource disable <name>
fiverust resource reload <name>
fiverust resource validate <path>

# Server management
fiverust server start [--config <file>]
fiverust server stop
fiverust server restart
fiverust server status
fiverust server logs [--follow]

# Code generation
fiverust generate natives --output src/natives.rs
fiverust generate scaffold <name> --type resource|gamemode|library
fiverust generate config --output server.toml
fiverust generate docs --output docs/

# Dependencies
fiverust deps check
fiverust deps update [packages...]
fiverust deps tree
fiverust deps audit

# Quality
fiverust check [--all]
fiverust clean [--all]
fiverust doctor [--fix]
```

## Scripting

FiveRust supports multiple scripting languages with full FiveM API compatibility:

### Lua (Luau)

```lua
-- client/main.lua
local resourceName = 'my-resource'

RegisterCommand('mymenu', function()
    SetNuiFocus(true, true)
    SendNUIMessage({ type = 'openMenu' })
end)

RegisterNUICallback('closeMenu', function(data, cb)
    SetNuiFocus(false, false)
    cb({ success = true })
end)
```

### JavaScript (ES2022)

```javascript
// client/nui.ts
class NUIManager {
    constructor() {
        this.callbacks = new Map();
    }
    
    async call(name, data) {
        return new Promise((resolve, reject) => {
            const id = ++this.requestId;
            this.callbacks.set(id, { resolve, reject });
            window.invokeNative('SEND_NUI_MESSAGE', JSON.stringify({
                type: 'callback', name, data, requestId: id
            }));
        });
    }
}
```

### Rust (Native SDK)

```rust
// client/src/main.rs
use fiverust_sdk::{command, event, nui, native};

#[command("mycommand")]
async fn my_command(ctx: CommandContext) -> Result<()> {
    ctx.reply("Hello from Rust!")?;
    Ok(())
}

#[event("onPlayerSpawn")]
async fn on_player_spawn(player: Player) {
    nui::send_message(&player, "welcome", json!({ "name": player.name() }));
}

#[native]
async fn get_player_data(player: Player) -> PlayerData {
    native::invoke(0x12345678, &[player.handle()]).await
}
```

### C# Support

```csharp
// client/Main.cs
using FiveRust.CSharp;

[Command("mycommand")]
public async Task MyCommand(CommandContext ctx)
{
    await ctx.ReplyAsync("Hello from C#!");
}

[Event("onPlayerSpawn")]
public async Task OnPlayerSpawn(Player player)
{
    await NUI.SendMessageAsync(player, "welcome", new { name = player.Name });
}
```

## Configuration

### Server Configuration (`server.toml`)

```toml
[server]
id = "my-server"
name = "My FiveRust Server"
game = "gta5"
max_players = 64
bind_address = "0.0.0.0"
port = 30120
onesync = "on"

[database]
type = "sqlite"
path = "data/server.db"

[networking]
bind.game_udp = "0.0.0.0:30120"
bind.http = "0.0.0.0:30121"
raknet.mtu = 1400
raknet.timeout_ms = 10000

[resources]
auto_start = ["fiverust-core", "my-resource"]

[scripting]
lua.enabled = true
javascript.enabled = true
rust.enabled = true
csharp.enabled = false

[console]
enabled = true
bind = "127.0.0.1:30122"

[metrics]
enabled = true
prometheus_port = 9090

[anti_cheat]
enabled = true
kernel_driver = false
```

### Resource Manifest (`resource.toml`)

```toml
[resource]
name = "my-resource"
version = "1.0.0"
author = "Your Name"
description = "A FiveRust resource"
game = "gta5"
api_version = "1.0.0"

[dependencies]
fiverust-core = "0.1"
fiverust-sdk = "0.1"

[files]
client = ["client/**/*.lua", "client/**/*.js"]
server = ["server/**/*.lua", "server/**/*.rs"]
shared = ["shared/**/*.lua"]
ui = ["ui/**/*"]
config = ["config/**/*"]

[exports]
client = ["getPlayerData", "openMenu"]
server = ["getServerConfig", "registerCallback"]

[events]
client = [{ name = "onPlayerSpawn", net = false }]
server = [{ name = "onPlayerConnecting", net = false }]
network = [{ name = "syncPlayerData", client = true, server = true }]

[permissions]
client = ["commands", "nui", "events"]
server = ["commands", "database", "http", "players"]

[config]
debug = { type = "bool", default = false }
max_players = { type = "int", default = 32 }
database_url = { type = "string", default = "sqlite://data/my-resource.db" }

[hot_reload]
enabled = true
debounce_ms = 500
watch = ["client/**/*", "server/**/*", "shared/**/*", "ui/**/*"]
```

## Documentation

Full documentation available at: **[docs.fiverust.dev](https://docs.fiverust.dev)**

- [Getting Started](https://docs.fiverust.dev/getting-started/)
- [Server Guide](https://docs.fiverust.dev/server/)
- [Client Guide](https://docs.fiverust.dev/client/)
- [Resource System](https://docs.fiverust.dev/resources/)
- [Scripting API](https://docs.fiverust.dev/scripting/)
- [Rust SDK](https://docs.fiverust.dev/rust-sdk/)
- [Networking](https://docs.fiverust.dev/networking/)
- [CLI Reference](https://docs.fiverust.dev/cli/)
- [Migration from FiveM](https://docs.fiverust.dev/migration/)

## Migration from FiveM

FiveRust maintains **full FiveM resource compatibility**:

1. **fxmanifest.lua** works unchanged
2. **Lua/JS resources** run without modification
3. **Native API** identical to FiveM
4. **NUI system** CEF-compatible
5. **OneSync** protocol compatible

```bash
# Validate existing resource
fiverust resource validate /path/to/fivem-resource

# Auto-convert to resource.toml
fiverust generate config --from-fxmanifest /path/to/fxmanifest.lua
```

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Code Style

```bash
# Format
cargo fmt --all

# Lint
cargo clippy --all-targets --all-features -- -D warnings

# Test
cargo test --all
```

### Conventional Commits

```
feat: add new NUI component system
fix: resolve memory leak in entity sync
docs: update Rust SDK documentation
refactor: simplify packet encoding
perf: optimize RakNet congestion control
test: add integration tests for resource hot-reload
chore: update dependencies
```

## Roadmap

- [x] Core server architecture
- [x] Client injection & hooking
- [x] RakNet-compatible networking
- [x] Resource system with hot reload
- [x] Lua/JavaScript scripting
- [x] Rust SDK with macros
- [x] NUI (CEF) integration
- [x] CLI tooling
- [ ] C# scripting support
- [ ] Voice chat (Opus)
- [ ] Anti-cheat kernel driver
- [ ] Web-based admin panel
- [ ] Resource registry/marketplace
- [ ] OneSync Infinity support
- [ ] RedM (RDR2) support

## License

MIT License - see [LICENSE](LICENSE) for details.

## Community

- **GitHub**: [RetrozDev/FiveRust](https://github.com/RetrozDev/FiveRust)
- **Discord**: [discord.gg/fiverust](https://discord.gg/fiverust)
- **Documentation**: [docs.fiverust.dev](https://docs.fiverust.dev)
- **Issues**: [GitHub Issues](https://github.com/RetrozDev/FiveRust/issues)

---

**Built with ❤️ in Rust for the GTA V multiplayer community.**