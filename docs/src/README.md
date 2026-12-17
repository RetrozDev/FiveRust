# FiveRust Documentation

<div class="hero">
    <div class="brand">
        <img src="{{root_path}}logo.png" alt="" class="brand-logo" aria-hidden="true" width="48" height="48">
        <span class="brand-text">FiveRust</span>
    </div>
    <h1>The GTA V multiplayer platform, rewritten in Rust</h1>
    <p class="hero-subtitle">FiveRust is a drop-in replacement for FiveM (FXServer + client), built from scratch in Rust for performance, memory safety, and modern developer experience.</p>
    <div class="hero-actions">
        <a href="getting-started/" class="btn btn-primary">Get Started ?</a>
        <a href="https://github.com/fiverust/fiverust" class="btn btn-secondary" target="_blank" rel="noopener">GitHub</a>
    </div>
</div>

## Why FiveRust?

<div class="comparison-table">
<table>
<thead>
<tr><th>Feature</th><th>FiveM</th><th>FiveRust</th></tr>
</thead>
<tbody>
<tr><td>Primary Language</td><td>C++ / C#</td><td class="better"><strong>Rust</strong></td></tr>
<tr><td>Memory Safety</td><td>Manual</td><td class="yes"><strong>Guaranteed</strong></td></tr>
<tr><td>Concurrency</td><td>Thread-per-request</td><td class="yes"><strong>Native async/await</strong></td></tr>
<tr><td>Performance</td><td>Good</td><td class="better"><strong>2-5? Faster</strong></td></tr>
<tr><td>Type Safety</td><td>Partial</td><td class="yes"><strong>Complete</strong></td></tr>
<tr><td>Hot Reload</td><td>Limited</td><td class="yes"><strong>Complete (all languages)</strong></td></tr>
<tr><td>Observability</td><td>Basic</td><td class="yes"><strong>Built-in (metrics, tracing)</strong></td></tr>
<tr><td>Extensibility</td><td>C# Plugins</td><td class="yes"><strong>Native Rust + WASM</strong></td></tr>
</tbody>
</table>
</div>

## Key Features

<div class="features">
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="20" height="14" rx="2"/>
                <path d="M8 21h8M12 17v4"/>
            </svg>
        </div>
        <h3>High-Performance Server</h3>
        <p>Async Rust architecture with Tokio, zero-copy resource management, integrated Prometheus metrics.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="7" height="9" rx="1"/>
                <rect x="15" y="3" width="7" height="9" rx="1"/>
                <rect x="2" y="14" width="7" height="7" rx="1"/>
                <rect x="15" y="14" width="7" height="7" rx="1"/>
            </svg>
        </div>
        <h3>Multi-Language</h3>
        <p>Lua (Luau), JavaScript (Boa), Rust (native SDK), C# (.NET 8+). Same API, native performance.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <circle cx="12" cy="12" r="10"/>
                <path d="M12 6v6l4 2"/>
            </svg>
        </div>
        <h3>RakNet-Compatible Networking</h3>
        <p>FiveM-compatible protocol, X25519+ChaCha20 encryption, LZ4/ZSTD compression, Opus spatial voice.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <polyline points="16 18 22 12 16 6"/>
                <polyline points="8 6 2 12 8 18"/>
            </svg>
        </div>
        <h3>Universal Hot Reload</h3>
        <p>Instant hot reload for Lua, JS, C#. Rust via incremental compilation (<1s).</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="20" height="14" rx="2"/>
                <path d="M8 21h8M12 17v4"/>
                <line x1="6" y1="9" x2="18" y2="9"/>
            </svg>
        </div>
        <h3>Type-Safe Rust SDK</h3>
        <p>Async-first API, `#[command]`, `#[event]` macros, ECS (Bevy), type-safe NUI, SQLx/SeaORM.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/>
            </svg>
        </div>
        <h3>Effortless FiveM Migration</h3>
        <p>fxmanifest.lua compatibility, existing resources work. Step-by-step migration guide included.</p>
    </div>
</div>

## Supported Languages

| Language | Runtime | Recommended For |
|----------|---------|-----------------|
| <span class="badge badge-rust">Rust</span> | Native (compiled) | Critical systems, high performance, type safety |
| <span class="badge badge-lua">Lua</span> | Luau (Roblox VM) | Gameplay, UI, rapid prototyping, existing resources |
| <span class="badge badge-js">JavaScript</span> | Boa (ES2022) | Web developers, NUI/React/Vue integration |
| <span class="badge badge-csharp">C#</span> | .NET 8+ | FiveM C# migration, complex business logic |

## Quick Start

```bash
# Install CLI
cargo install fiverust-cli

# Create project
fiverust new my-server --template lua

# Run in dev
cd my-server && fiverust dev
```

## Architecture

```
fiverust/
??? fiverust-server/      # Core server (Rust, Tokio)
??? fiverust-client/      # GTA V injection, hooking, NUI
??? fiverust-sdk/         # Rust SDK (macros, ECS, NUI)
??? fiverust-cli/         # Cargo-style CLI
??? fiverust-common/      # Shared types, protocol
??? resources/            # Built-in resources
```

## Platforms

| Component | Supported |
|-----------|-----------|
| **Server** | Linux (Ubuntu 22.04+, Debian 12+), Windows Server 2019+ |
| **Client** | Windows 10/11 (Steam/Epic/Rockstar Launcher) |
| **Scripting** | Lua 5.1+/Luau, ES2022 JS, Rust 2021+, C# 12+ |

## Community

- **GitHub**: [github.com/fiverust/fiverust](https://github.com/fiverust/fiverust)
- **Discord**: [discord.gg/fiverust](https://discord.gg/fiverust)
- **Issues**: [Report a bug](https://github.com/fiverust/fiverust/issues)
- **Discussions**: [Q&A, ideas](https://github.com/fiverust/fiverust/discussions)

## License

FiveRust is licensed under the **MIT License**. See [LICENSE](https://github.com/fiverust/fiverust/blob/main/LICENSE).

---

<div class="admonition tip">
<p class="admonition-title">?? New to FiveRust?</p>
<p>Start with the <a href="getting-started/">Getting Started Guide</a> to install FiveRust and create your first resource in 5 minutes.</p>
</div>

<div class="admonition note">
<p class="admonition-title">?? Migrating from FiveM?</p>
<p>Check the <a href="migration/">Migration Guide</a> to convert your existing resources without rewriting code.</p>
</div>
