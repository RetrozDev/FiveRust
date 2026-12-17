# Scripting Guide

FiveRust supports multiple scripting languages: **Lua (Luau)**, **JavaScript (Boa)**, **Rust**, and **C#**.

## Language Overview

| Language | Engine | Use Case |
|----------|--------|----------|
| **Lua** | Luau (Roblox VM) | Gameplay logic, UI, rapid prototyping |
| **JavaScript** | Boa | Web developers, NUI integration |
| **Rust** | Native (compiled) | High-performance systems, core modules |
| **C#** | .NET 8+ | Existing FiveM/C# resources |

## Quick Start

### Lua (Luau)
```lua
-- client/main.lua
local function notify(message)
    lib.notify({ title = 'FiveRust', description = message, type = 'info' })
end

RegisterCommand('hello', function()
    notify('Hello from Lua!')
end)
```

### JavaScript (Boa)
```javascript
// client/main.js
function notify(message) {
    emit('chat:addMessage', { args: ['FiveRust', message] });
}

registerCommand('hello', () => {
    notify('Hello from JavaScript!');
});
```

### Rust (Native SDK)
```rust
// src/main.rs
use fiverust_sdk::prelude::*;

#[resource_main]
async fn main() -> Result<()> {
    register_command("hello", || {
        notify("Hello from Rust!");
    }).await?;
    
    Ok(())
}
```

## Sections

- [Lua (Luau)](lua.md) ??? Luau syntax, APIs, patterns
- [JavaScript (Boa)](javascript.md) ??? ES2022, Boa specifics
- [Rust SDK](rust.md) ??? Native development
- [C# Support](csharp.md) ??? .NET integration
- [Native API](native-api.md) ??? Cross-language native calls
- [Events & Callbacks](events.md) ??? Event system
- [NUI Integration](nui.md) ??? UI communication

## Choosing a Language

| Need | Recommended |
|------|-------------|
| Rapid iteration | Lua |
| Web team familiarity | JavaScript |
| Performance-critical | Rust |
| Migration from FiveM C# | C# |
| Complex logic, type safety | Rust |

## Next Steps

Start with [Lua (Luau)](lua.md) for the most familiar FiveM-like experience, or [Rust SDK](rust.md) for maximum performance.

