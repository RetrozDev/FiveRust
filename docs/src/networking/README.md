# Networking

FiveRust implements a RakNet-compatible protocol for GTA V multiplayer with modern Rust async architecture.

## Protocol Overview

```
┌─────────────────────────────────────────────────────────────┐
                    FiveRust Networking                         
├─────────────────────────────────────────────────────────────┤
  ┌──────────────┐  ┌──────────────┐  ┌────────────────────┐  │
  │   RakNet     │  │  Encryption  │  │  Compression       │  │
  │  Compatible  │──►│  (X25519)    │──►│  (LZ4/ZSTD)      │  │
  └──────────────┘  └──────────────┘  └────────────────────┘  │
         │                 │                    │              │
         ▼                 ▼                    ▼              │
  ┌────────────────────────────────────────────────────────┐  │
  │              Reliability Layer                          │  │
  │  Unreliable │ Reliable │ Reliable Ordered │ Sequenced   │  │
  └────────────────────────────────────────────────────────┘  │
         │                                                    │
         ▼                                                    │
  ┌────────────────────────────────────────────────────────┐  │
  │              Feature Layer                              │  │
  │  Entity Sync │ RPC │ Voice │ Chat │ Commands │ Events  │  │
  └────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## Key Features

| Feature | Description |
|---------|-------------|
| **RakNet Compatible** | Drop-in replacement for FiveM networking |
| **Encryption** | X25519 key exchange, ChaCha20-Poly1305 |
| **Compression** | LZ4 (fast) / ZSTD (ratio) per-packet |
| **Entity Sync** | Deterministic, interpolated, prioritized |
| **RPC** | Type-safe, async, with timeouts |
| **Voice** | Opus codec, spatial, encrypted |
| **IPv6 Ready** | Dual-stack support |

## Quick Start

```rust
// Server: Register RPC
#[rpc]
async fn get_player_stats(player: Player) -> PlayerStats {
    database.get_stats(player.id()).await
}

// Client: Call RPC
let stats = rpc::call("get_player_stats", ()).await?;
```

## Sections

- [Protocol](protocol.md) — Packet structure, handshake
- [RakNet Compatibility](raknet.md) — FiveM compatibility details
- [Entity Sync](entity-sync.md) — Position, state, ownership
- [RPC System](rpc.md) — Remote procedure calls
- [Voice](voice.md) — Voice chat implementation
- [Encryption](encryption.md) — Security details

## Performance

- **Zero-copy** serialization where possible
- **Lock-free** packet queues
- **Batching** for small packets
- **Priority** queues for critical data
- **~50k packets/sec** on single core

## Next Steps

Read [Protocol](protocol.md) for wire format details, or [Entity Sync](entity-sync.md) for game object replication.