# Getting Started

Welcome to FiveRust! This guide will help you install FiveRust, create your first project, and understand the project structure.

## What You'll Learn

- How to install FiveRust on your system
- Create a new FiveRust project from templates
- Understand the project structure and configuration
- Run your first server and connect with the client

## Prerequisites

Before you begin, ensure you have:

| Requirement | Version | Notes |
|-------------|---------|-------|
| **Rust** | 1.75+ | Install via [rustup](https://rustup.rs/) |
| **Git** | 2.40+ | For version control |
| **CMake** | 3.25+ | Required for some dependencies |
| **GTA V** | Latest | Steam/Epic/Rockstar Launcher version |

### Platform-Specific Requirements

**Linux (Ubuntu 22.04+, Debian 12+):**
```bash
sudo apt update && sudo apt install -y \
  build-essential cmake pkg-config libssl-dev \
  libx11-dev libxcb-dev libwayland-dev \
  libasound2-dev libpulse-dev libudev-dev
```

**Windows Server 2019+ / Windows 10/11:**
- Visual Studio 2022 with "Desktop development with C++" workload
- Windows 10 SDK (10.0.22621.0 or later)

## Quick Navigation

| Guide | Description |
|-------|-------------|
| [Installation](./installation.md) | Install FiveRust CLI and dependencies |
| [Quick Start](./quick-start.md) | Create and run your first project in 5 minutes |
| [Project Structure](./project-structure.md) | Understand the generated project layout |
| [Configuration](./configuration.md) | Configure server, client, and resources |

## Next Steps

Start with **[Installation](./installation.md)** to set up your development environment, then follow the **[Quick Start](./quick-start.md)** guide to create your first resource.

