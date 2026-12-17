# FiveRust Documentation

> **FiveRust** — A complete FiveM-compatible multiplayer platform for GTA V, written entirely in Rust.

![FiveRust Logo](../logo-five-rust.png)

## What is FiveRust?

FiveRust is a **drop-in replacement for FiveM** (FXServer + client) built from the ground up in Rust. It provides:

- **Server**: FXServer-compatible game server with resource management, scripting, networking
- **Client**: GTA V injection, native hooking, NUI (CEF), asset streaming
- **Resource System**: Manifest parsing (fxmanifest.lua + resource.toml), lifecycle, dependencies, hot-reload
- **Scripting**: Lua (Luau), JavaScript (Boa), Rust (native SDK), C# support
- **Networking**: RakNet-compatible protocol, entity sync, RPC, voice, encryption
- **Rust SDK**: Type-safe, async-first API with macros for high-performance resources
- **CLI**: Project management, building, development server, packaging

## Why FiveRust?

| Feature | FiveM | FiveRust |
|---------|-------|----------|
| Language | C++/C#/Lua | **Rust** |
| Memory Safety | Manual | **Guaranteed** |
| Concurrency | Thread-per-request | **Async/await** |
| Performance | Good | **Excellent** |
| Type Safety | Partial | **Full** |
| Hot Reload | Limited | **Full** |
| Observability | Basic | **Built-in** |
| Extensibility | Plugins | **Native Rust** |

## Quick Links

- [Getting Started](getting-started/README.md) — Install and create your first project
- [Server Documentation](server/README.md) — Server architecture and configuration
- [Client Documentation](client/README.md) — Client internals and API
- [Resource System](resources/README.md) — Creating and managing resources
- [Scripting Guide](scripting/README.md) — Lua, JS, Rust, C# scripting
- [Rust SDK](rust-sdk/README.md) — Native Rust resource development
- [CLI Reference](cli/README.md) — Command-line tools
- [Migration Guide](migration/README.md) — Moving from FiveM

## Platform Support

- **Server**: Linux (Ubuntu 22.04+, Debian 12+), Windows Server 2019+
- **Client**: Windows 10/11 (GTA V Steam/Epic/Rockstar Launcher)
- **Scripting**: Lua 5.1+/Luau, ES2022 JavaScript, Rust 2021+, C# 12+

## License

FiveRust is licensed under the **MIT License**. See [LICENSE](../LICENSE) for details.

## Community

- **GitHub**: [github.com/fiverust/fiverust](https://github.com/fiverust/fiverust)
- **Discord**: [discord.gg/fiverust](https://discord.gg/fiverust)
- **Documentation**: [docs.fiverust.dev](https://docs.fiverust.dev)

---

*Built with ❤️ in Rust for the GTA V multiplayer community.*