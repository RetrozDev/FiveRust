# Configuration

Configure FiveRust server, client, and resources.

## Server Configuration

### `server.toml` ??? Main Server Config

```toml
# server.toml
[server]
name = "My FiveRust Server"
description = "A FiveRust powered GTA V server"
max_players = 64
gamemode = "freeroam"
website = "https://example.com"
language = "en"

[network]
bind_ip = "0.0.0.0"
port = 30120
# RakNet settings
max_connections = 100
connection_timeout = 30
packet_size = 1400

[database]
type = "mysql"  # mysql, postgresql, sqlite
host = "localhost"
port = 3306
name = "fiverust"
user = "fiverust"
password = "changeme"
pool_size = 10
timeout = 30

[resources]
# Auto-start resources
auto_start = [
    "fiverust-core",
    "fiverust-chat",
    "fiverust-spawnmanager",
    "my-gamemode"
]
# Resource directory
resource_dir = "resources"
# Hot reload in development
hot_reload = true

[logging]
level = "info"  # trace, debug, info, warn, error
format = "json"  # json, pretty
output = "stdout"  # stdout, file, both
file_path = "logs/server.log"
max_file_size = "100MB"
max_files = 10

[security]
# Anti-cheat
anti_cheat = true
# Rate limiting
rate_limit = 100
# Encryption
encryption = true

[voice]
enabled = true
port = 30121
quality = "medium"  # low, medium, high
encryption = true
```

### Environment Variables

```bash
# Server
export FIVERRUST_SERVER_NAME="My Server"
export FIVERRUST_MAX_PLAYERS=128
export FIVERRUST_DATABASE_URL="mysql://user:pass@localhost/fiverust"

# Network
export FIVERRUST_BIND_IP="0.0.0.0"
export FIVERRUST_PORT=30120

# Runtime
export RUST_LOG=info
export RUST_BACKTRACE=1
```

## Client Configuration

### `client.toml` ??? Client Config

```toml
# client.toml
[client]
# GTA V installation path (auto-detected if empty)
gta_path = ""

[graphics]
# Rendering
vsync = true
max_fps = 144
resolution = "1920x1080"
fullscreen = true
borderless = false

[nui]
# CEF settings
cef_cache_path = "./cache/cef"
cef_log_path = "./logs/cef.log"
enable_gpu = true
dev_tools = false
dev_tools_port = 9222

[network]
# Connection
server_ip = "127.0.0.1"
server_port = 30120
timeout = 10
reconnect_attempts = 5
reconnect_delay = 2

[audio]
# Voice chat
voice_enabled = true
voice_input_device = "default"
voice_output_device = "default"
voice_volume = 0.8
push_to_talk = true
push_to_talk_key = "CAPITAL"  # Left Alt

[anti_cheat]
enabled = true
scan_interval = 5000
report_suspicious = true
```

## Resource Configuration

### `resource.toml` ??? Per-Resource Config

```toml
[resource]
name = "my-resource"
version = "1.0.0"
description = "My awesome resource"
authors = ["Author Name"]
license = "MIT"
repository = "https://github.com/author/my-resource"
category = "gamemode"
tags = ["roleplay", "framework"]
# FiveM compatibility
fxmanifest = "fxmanifest.lua"

[build]
rust_crate = "my_resource"
rust_profile = "release"
hot_reload = true
# Custom build script
build_script = "build.rs"

[dependencies]
# Required resources (loaded before this)
required = [
    "fiverust-core",
    "fiverust-database"
]
# Optional resources (loaded if present)
optional = [
    "fiverust-inventory",
    "fiverust-jobs"
]
# Conflicts (cannot load together)
conflicts = [
    "other-gamemode"
]

[permissions]
# Server-side permissions
server = [
    "commands",       # Register commands
    "database",       # Database access
    "http",           # HTTP requests
    "file_io",        # File system access
    "player_mgmt",    # Player management
    "entity_mgmt"     # Entity management
]
# Client-side permissions
client = [
    "nui",            # NUI access
    "input",          # Input handling
    "audio",          # Audio playback
    "rendering",      # Custom rendering
    "natives"         # Native invocation
]

[hooks]
# Lifecycle hooks (relative to resource root)
on_start = "server/hooks/on_start.lua"
on_stop = "server/hooks/on_stop.lua"
on_reload = "server/hooks/on_reload.lua"
on_player_join = "server/hooks/on_player_join.lua"
on_player_leave = "server/hooks/on_player_leave.lua"

[nui]
# NUI configuration
spa = true
dev_server = "http://localhost:5173"
# Custom headers
headers = [
    "Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'",
    "X-Frame-Options: DENY"
]

[database]
# Resource-specific database
enabled = true
migrations_dir = "migrations"
# Tables this resource manages
tables = [
    "players",
    "vehicles",
    "properties"
]

[assets]
# Streamed assets
stream = true
# Asset manifest
manifest = "assets/manifest.json"
# CDN for production
cdn_url = "https://cdn.example.com/assets/my-resource"
```

## Configuration Precedence

1. **Defaults** (built-in)
2. **Config files** (`server.toml`, `client.toml`, `resource.toml`)
3. **Environment variables** (`FIVERRUST_*`)
4. **Command-line flags** (`--config`, `--port`, etc.)

```bash
# Override via CLI
fiverust run server --port 30130 --max-players 128
fiverust run client --server-ip 192.168.1.100
```

## Configuration Validation

```bash
# Validate all configs
fiverust config validate

# Validate specific file
fiverust config validate --file server.toml

# Show effective config (merged)
fiverust config show
```

## Hot Reload Configuration

Enable hot reload for development:

```toml
# In server.toml
[resources]
hot_reload = true
watch_dirs = ["resources"]
debounce_ms = 500
```

```toml
# In resource.toml
[build]
hot_reload = true
```

## Production Checklist

- [ ] Set strong database passwords
- [ ] Enable encryption (`encryption = true`)
- [ ] Configure rate limiting
- [ ] Set up SSL/TLS for voice
- [ ] Configure logging to files
- [ ] Set `hot_reload = false`
- [ ] Use `rust_profile = "release"`
- [ ] Configure CDN for assets
- [ ] Set up monitoring/alerts
- [ ] Configure backups

## Next Steps

- [Server Architecture](../server/architecture.md)
- [Resource System](../resources/README.md)
- [CLI Reference](../cli/README.md)

