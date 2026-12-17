# Client Documentation

FiveRust client injects into GTA V, providing native hooking, NUI (CEF), asset streaming, and anti-cheat.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
                    FiveRust Client                             
├─────────────────────────────────────────────────────────────┤
  ┌──────────────┐  ┌──────────────┐  ┌────────────────────┐  │
  │  Injection   │  │   Hooking    │  │    Natives         │  │
  │  (DLL/Loader)│──►│  (Trampoline)│──►│   Registry/Invoke  │  │
  └──────────────┘  └──────────────┘  └────────────────────┘  │
         │                 │                    │              │
         ▼                 ▼                    ▼              │
  ┌──────────────┐  ┌──────────────┐  ┌────────────────────┐  │
  │   Memory     │  │    NUI       │  │    Streaming       │  │
  │  Management  │  │   (CEF)      │  │  (Assets/Entities) │  │
  └──────────────┘  └──────────────┘  └────────────────────┘  │
         │                 │                    │              │
         └────────────────┴────────────────────┘               │
                          │                                    │
                 ┌────────┴────────┐                           │
                 │   Networking    │                           │
                 │  (RakNet Client)│                           │
                 └─────────────────┘                           │
└─────────────────────────────────────────────────────────────┘
```

## Core Components

| Component | Description | Technology |
|-----------|-------------|------------|
| **Injection** | DLL injection / process hollowing | Rust, Windows API |
| **Hooking** | Inline, trampoline, VMT hooks | Custom asm |
| **Natives** | Cross-platform native invocation | Generated bindings |
| **NUI** | CEF-based Web UI | cef-rs, Chromium |
| **Streaming** | Asset/entity streaming | Custom protocol |
| **Anti-Cheat** | Integrity, memory, behavior | Kernel/user mode |

## Quick Links

- [Architecture](./architecture.md) — Client internals
- [Injection & Hooking](./injection-hooking.md) — How injection works
- [Natives System](./natives.md) — Native registration & invocation
- [NUI (Web UI)](./nui.md) — CEF integration, messaging
- [Asset Streaming](./streaming.md) — Models, textures, audio
- [Anti-Cheat](./anti-cheat.md) — Protection layers

## Key Features

### Native Invocation
```lua
-- Lua
local ped = PlayerPedId()
local coords = GetEntityCoords(ped)

-- Rust (via SDK)
let coords = natives::get_entity_coords(ped, true)?;
```

### NUI (React/Vue/Svelte)
```javascript
// ui/app.js
fetchNui('getPlayerData', {}).then(data => {
    renderPlayerHud(data);
});

// Lua callback
RegisterNUICallback('getPlayerData', (_, cb) => {
    cb(GetPlayerData());
});
```

### Asset Streaming
```lua
-- Request model
RequestModel(`adder`)
while not HasModelLoaded(`adder`) do Wait(0) end

-- FiveRust: async/await
local model = await Streaming.requestModel('adder')
```

## Injection Methods

| Method | Description | Use Case |
|--------|-------------|----------|
| **DLL Injection** | Standard `LoadLibrary` | Development, testing |
| **Process Hollowing** | Replace suspended process | Production, stealth |
| **Manual Mapping** | Map DLL without disk | Anti-cheat evasion |

## System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| OS | Windows 10 1909+ | Windows 11 22H2+ |
| CPU | 4 cores | 8+ cores |
| RAM | 8 GB | 16+ GB |
| GPU | DX11 / 2 GB VRAM | DX12 / 8+ GB VRAM |
| GTA V | Latest update | Latest update |

## Anti-Cheat

FiveRust includes multi-layer protection:

1. **Integrity Checks** — Code, memory, imports
2. **Behavioral Analysis** — Impossible actions, speed
3. **Kernel Driver** (optional) — Memory protection
4. **Server-side Validation** — Authority checks

## Next Steps

Start with [Architecture](./architecture.md) to understand the client internals, then [Natives](./natives.md) for scripting.