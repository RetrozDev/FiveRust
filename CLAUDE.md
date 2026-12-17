# FiveRust - Project Memory

## Project Overview
Building a complete FiveM replacement in Rust: client + server, GTA V injection, native hooking, NUI, streaming, scripting (Lua/JS/Rust), RakNet-compatible networking, anti-cheat, resource system.

## Architecture

```
FiveRust/
├── server-core/         # FXServer-compatible game server
├── client-core/         # GTA V injection, hooks, NUI, streaming
├── resource-system/     # Manifest, lifecycle, deps, hot-reload
├── scripting-runtime/   # Lua (mlua), JS (boa), Rust SDK, C#
├── networking/          # RakNet-compatible, sync, RPC, voice
├── rust-sdk/            # Resource SDK with macros, async APIs
├── cli/                 # fiverust CLI tooling
├── docs/                # mdBook documentation
├── examples/            # Base, ESX-like, standalone resources
└── tools/               # Build tools, memory scanner, etc.
```

## Key Technical Decisions

| Component | Choice | Rationale |
|-----------|--------|-----------|
| Async Runtime | Tokio | Mature, performant, multi-threaded |
| Lua | mlua (Luau) | Fast, sandboxed, async support |
| JS | Boa | Pure Rust, no V8 dependency |
| Networking | Custom RakNet-compatible | FiveM protocol compatibility |
| NUI | CEF (Chromium Embedded) | Industry standard, FiveM compatible |
| Injection | Manual mapping + VEH | Stealth, stability |
| Hooking | Detours/MinHook style | Reliable, x64 support |
| Anti-cheat | Kernel driver (optional) | Server-side authority first |
| Serialization | bincode + serde | Fast, compact, versioned |
| Config | Figment (TOML + env) | Layered, type-safe |

## Current Progress

### Completed
- [x] Workspace Cargo.toml with all dependencies
- [x] server-core/Cargo.toml + lib.rs + config module
- [x] client-core/Cargo.toml
- [x] Directory structure

### In Progress
- [ ] server-core: bootstrap, event_bus, console, metrics
- [ ] client-core: injection, hooking, memory, NUI, streaming
- [ ] resource-system: manifest, loader, hot-reload
- [ ] scripting-runtime: Lua/JS/Rust runtimes
- [ ] networking: RakNet, entity sync, RPC
- [ ] rust-sdk: macros, entity/component, NUI bridge
- [ ] docs: mdBook setup, guides, API reference
- [ ] cli: fiverust command
- [ ] examples: base, esx-like, standalone

## Important Paths

- Workspace: `C:\Users\Ryan\Dev\FiveRust`
- GTA V install detection needed for client dev
- FiveM protocol docs: https://github.com/citizenfx/fivem

## Next Steps

1. Complete server-core modules (bootstrap, event_bus, console, metrics)
2. Start client-core injection/hooking foundation
3. Define shared protocol types (networking)
4. Build resource system with manifest parsing
5. Implement Lua runtime with FiveM API compatibility

## Notes

- **No reverse engineering GTA V** - we hook via public natives/documentation
- **FiveM protocol compatibility** = existing resources work unchanged
- **Rust SDK** = new way to write high-perf resources
- **Anti-cheat** = server-authoritative first, kernel driver optional
- **Legal** = requires legal GTA V copy, no game file modification