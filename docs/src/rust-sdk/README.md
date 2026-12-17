# Rust SDK

Native Rust development for FiveRust with type-safe APIs, async/await, and zero-cost abstractions.

## Features

- **Type-safe** native API bindings
- **Async/await** throughout
- **ECS** (Entity Component System) via `bevy_ecs`
- **Macros** for boilerplate reduction
- **NUI bridge** for React/Vue/Svelte
- **Database** via `sqlx`/`sea-orm`
- **Hot reload** for development

## Quick Start

```bash
# Create new Rust resource
fiverust new my-resource --template rust

# Or add to existing resource
# Edit Cargo.toml:
[dependencies]
fiverust-sdk = { path = "../../../rust-sdk" }
```

## Basic Resource

```rust
// src/main.rs
use fiverust_sdk::prelude::*;

#[resource_main]
async fn main() -> Result<()> {
    info!("My Rust resource starting!");
    
    // Register command
    register_command("rust_hello", || {
        notify("Hello from native Rust!");
    }).await?;
    
    // Event handler
    on_event("player_joined", |player: Player| {
        info!("Player joined: {}", player.name());
    }).await?;
    
    Ok(())
}
```

## Sections

- [Getting Started](getting-started.md) ??? Setup, project structure
- [Macros](macros.md) ??? `#[resource_main]`, `#[command]`, `#[event]`
- [Entity Component System](ecs.md) ??? Bevy ECS integration
- [Async Patterns](async.md) ??? Tokio, streams, channels
- [NUI Bridge](nui.md) ??? Type-safe UI communication
- [Networking](networking.md) ??? RPC, entity sync
- [Database](database.md) ??? SQLx, migrations

## Why Rust?

| Aspect | Benefit |
|--------|---------|
| Memory safety | No segfaults, no data races |
| Performance | Zero-cost abstractions, SIMD |
| Concurrency | Fearless async, no deadlocks |
| Type safety | Catch bugs at compile time |
| Ecosystem | Crates.io, excellent tooling |

## Next Steps

Read [Getting Started](getting-started.md) to set up your first Rust resource.

