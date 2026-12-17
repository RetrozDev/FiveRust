# Server Documentation

FiveRust server is a drop-in replacement for FXServer, built in Rust for performance, safety, and observability.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
                    FiveRust Server                             
├─────────────────────────────────────────────────────────────┤
  ┌──────────────┐  ┌──────────────┐  ┌────────────────────┐  │
  │  Resource    │  │  Scripting   │  │    Networking      │  │
  │  Manager     │◄─│  Runtime     │◄─│    (RakNet)        │  │
  └──────────────┘  └──────────────┘  └────────────────────┘  │
         ▲                 ▲                    ▲              │
         │                 │                    │              │
  ┌──────┴──────┐  ┌──────┴──────┐      ┌───────┴───────┐     │
  │  Database   │  │   Events    │      │  Entity Sync  │     │
  │  (SQL/NoSQL)│  │   System    │      │  RPC / Voice  │     │
  └─────────────┘  └─────────────┘      └───────────────┘     │
         ▲                                     ▲               │
         └─────────────────────────────────────┘               │
                          │                                    │
                 ┌────────┴────────┐                           │
                 │  Monitoring     │                           │
                 │  (Metrics/Logs) │                           │
                 └─────────────────┘                           │
└─────────────────────────────────────────────────────────────┘
```

## Core Components

| Component | Description | Technology |
|-----------|-------------|------------|
| **Resource Manager** | Load, start, stop, hot-reload resources | Rust, async |
| **Scripting Runtime** | Lua (Luau), JS (Boa), Rust, C# | mlua, boa |
| **Networking** | RakNet-compatible protocol | Custom Rust impl |
| **Entity Sync** | Position, state, ownership | Deterministic |
| **Database** | MySQL, PostgreSQL, SQLite | sqlx, sea-orm |
| **Monitoring** | Prometheus metrics, tracing | metrics, tracing |

## Quick Links

- [Architecture](./architecture.md) — Internal design and data flow
- [Configuration](./configuration.md) — Server.toml reference
- [Resource Management](./resource-management.md) — Loading, lifecycle, deps
- [Scripting](./scripting.md) — Server-side scripting APIs
- [Networking](./networking.md) — Protocol, sync, RPC
- [Monitoring](./monitoring.md) — Metrics, logs, profiling
- [Administration](./administration.md) — Commands, RCON, players

## Key Features

### Hot Reload
```bash
# Resources reload on file change
fiverust dev
# Or in production
fiverust run server --hot-reload
```

### Resource Dependencies
```toml
# resource.toml
[dependencies]
required = ["fiverust-core", "fiverust-database"]
optional = ["fiverust-inventory"]
```

### Built-in Monitoring
```bash
# Prometheus metrics at /metrics
curl http://localhost:30120/metrics

# Health check
curl http://localhost:30120/health
```

## Getting Started

```bash
# Create server project
fiverust new my-server --template server

# Configure
cd my-server
# Edit server.toml

# Run development server
fiverust dev

# Run production
fiverust build --release
fiverust run server
```

## System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| CPU | 2 cores | 8+ cores |
| RAM | 4 GB | 16+ GB |
| Storage | 10 GB SSD | 50+ GB NVMe |
| Network | 100 Mbps | 1 Gbps |
| OS | Ubuntu 22.04 / Win Server 2019 | Latest LTS |

## Performance

- **Async/await** throughout — no thread-per-connection
- **Lock-free** data structures (dashmap, crossbeam)
- **Connection pooling** for database
- **Zero-copy** networking where possible
- **SIMD** optimized entity serialization

## Next Steps

Start with [Architecture](./architecture.md) to understand the internals, then [Configuration](./configuration.md) to set up your server.