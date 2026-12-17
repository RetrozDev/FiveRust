<div class="hero">
  <span class="eyebrow"><span class="dot"></span>FiveM-compatible &middot; Written in Rust</span>
  <h1>The GTA&nbsp;V multiplayer platform, <span class="grad">rewritten in Rust</span></h1>
  <p class="hero-subtitle">FiveRust is a drop-in replacement for FiveM (FXServer + client), built from scratch in Rust for performance, memory safety, and a modern developer experience.</p>
  <div class="hero-actions">
    <a href="getting-started/index.html" class="btn btn-primary">Get started <span aria-hidden="true">&rarr;</span></a>
    <a href="https://github.com/RetrozDev/FiveRust" class="btn btn-secondary" target="_blank" rel="noopener">View on GitHub</a>
  </div>
  <div class="hero-install"><span class="prompt">$</span><code>cargo install fiverust-cli</code><button type="button">Copy</button></div>
  <ul class="hero-stats">
    <li><strong>4</strong><span>scripting languages</span></li>
    <li><strong>2&ndash;5&times;</strong><span>faster than FiveM</span></li>
    <li><strong>&lt;1s</strong><span>Rust hot reload</span></li>
    <li><strong>MIT</strong><span>open source</span></li>
  </ul>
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
<tr><td>Performance</td><td>Good</td><td class="better"><strong>2&ndash;5&times. Faster</strong></td></tr>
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
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/></svg>
    </div>
    <h3>High-Performance Server</h3>
    <p>Async Rust architecture with Tokio, zero-copy resource management and integrated Prometheus metrics.</p>
  </div>
  <div class="feature">
    <div class="feature-icon">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="7" height="9" rx="1"/><rect x="14" y="3" width="7" height="5" rx="1"/><rect x="14" y="12" width="7" height="9" rx="1"/><rect x="3" y="16" width="7" height="5" rx="1"/></svg>
    </div>
    <h3>Multi-Language</h3>
    <p>Lua (Luau), JavaScript (Boa), Rust (native SDK) and C# (.NET 8+). Same API, native performance.</p>
  </div>
  <div class="feature">
    <div class="feature-icon">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M1.42 9a16 16 0 0 1 21.16 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><circle cx="12" cy="20" r="1"/></svg>
    </div>
    <h3>RakNet-Compatible Networking</h3>
    <p>FiveM-compatible protocol, X25519 + ChaCha20 encryption, LZ4/ZSTD compression and Opus spatial voice.</p>
  </div>
  <div class="feature">
    <div class="feature-icon">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 2 3 14h9l-1 8 10-12h-9z"/></svg>
    </div>
    <h3>Universal Hot Reload</h3>
    <p>Instant hot reload for Lua, JS and C#. Rust via incremental compilation (&lt;1s).</p>
  </div>
  <div class="feature">
    <div class="feature-icon">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
    </div>
    <h3>Type-Safe Rust SDK</h3>
    <p>Async-first API, <code>#[command]</code> and <code>#[event]</code> macros, ECS (Bevy), type-safe NUI, SQLx/SeaORM.</p>
  </div>
  <div class="feature">
    <div class="feature-icon">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 1l4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="M7 23l-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/></svg>
    </div>
    <h3>Effortless FiveM Migration</h3>
    <p><code>fxmanifest.lua</code> compatibility, existing resources just work. Step-by-step migration guide included.</p>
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

```text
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

## Where to go next

<div class="cards">
  <a class="card" href="getting-started/index.html">
    <span class="card-kicker">New to FiveRust?</span>
    <strong>Getting Started</strong>
    <span class="card-text">Install FiveRust and create your first resource in 5 minutes.</span>
    <span class="card-go">Start here</span>
  </a>
  <a class="card" href="migration/index.html">
    <span class="card-kicker">Coming from FiveM?</span>
    <strong>Migration Guide</strong>
    <span class="card-text">Convert your existing resources without rewriting code.</span>
    <span class="card-go">Migrate</span>
  </a>
  <a class="card" href="rust-sdk/index.html">
    <span class="card-kicker">Building in Rust</span>
    <strong>Rust SDK</strong>
    <span class="card-text">Macros, async patterns, ECS and a type-safe NUI bridge.</span>
    <span class="card-go">Explore the SDK</span>
  </a>
  <a class="card" href="api/index.html">
    <span class="card-kicker">Looking something up?</span>
    <strong>API Reference</strong>
    <span class="card-text">Server, client, resource, scripting and networking APIs.</span>
    <span class="card-go">Open reference</span>
  </a>
</div>

## Community

- **GitHub**: [github.com/RetrozDev/FiveRust](https://github.com/RetrozDev/FiveRust)
- **Discord**: [discord.gg/fiverust](https://discord.gg/fiverust)
- **Issues**: [Report a bug](https://github.com/RetrozDev/FiveRust/issues)
- **Discussions**: [Q&A, ideas](https://github.com/RetrozDev/FiveRust/discussions)

## License

FiveRust is licensed under the **MIT License**. See [LICENSE](https://github.com/RetrozDev/FiveRust/blob/main/LICENSE).

