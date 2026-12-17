# Resource System

FiveRust's resource system is fully compatible with FiveM's `fxmanifest.lua` and extends it with `resource.toml` for advanced features.

## Manifest Files

### `fxmanifest.lua` ??? FiveM Compatibility

```lua
fx_version 'cerulean'
game 'gta5'

author 'Your Name'
description 'Resource description'
version '1.0.0'

-- Lua scripts
client_scripts {
    'client/main.lua',
    'client/**/*.lua'
}

server_scripts {
    'server/main.lua',
    '@oxmysql/lib/MySQL.lua'
}

shared_scripts {
    'shared/**/*.lua',
    '@fiverust-core/shared/utils.lua'
}

-- JavaScript (Boa)
client_scripts {
    'client/main.js'
}

-- Rust (compiled)
-- Built via Cargo, loaded as native module

-- NUI
ui_page 'ui/index.html'
files {
    'ui/index.html',
    'ui/**/*'
}

-- Data files
files {
    'data/vehicles.meta',
    'data/handling.meta'
}
data_file 'VEHICLE_METADATA_FILE' 'data/vehicles.meta'
data_file 'HANDLING_FILE' 'data/handling.meta'

-- Exports
client_exports {
    'getPlayerData',
    'getVehicleData'
}
server_exports {
    'savePlayerData',
    'getServerConfig'
}

-- Dependencies
dependencies {
    'fiverust-core',
    'fiverust-database'
}
```

### `resource.toml` ??? FiveRust Extensions

```toml
[resource]
name = "my-resource"
version = "1.0.0"
description = "Enhanced resource with FiveRust features"
authors = ["Author"]
license = "MIT"
repository = "https://github.com/author/my-resource"
category = "gamemode"  # gamemode, library, utility, ui, vehicle, weapon
tags = ["roleplay", "framework", "esx-like"]

[build]
rust_crate = "my_resource"
rust_profile = "release"
hot_reload = true
build_script = "build.rs"
# Custom features
features = ["database", "nui", "voice"]

[dependencies]
# Load order: required ??? optional ??? this resource
required = [
    "fiverust-core",        # Core APIs
    "fiverust-database",    # Database access
]
optional = [
    "fiverust-inventory",   # If present, enable inventory features
    "fiverust-jobs",        # If present, enable job system
]
conflicts = [
    "other-gamemode",       # Cannot run together
]

[permissions]
# Granular permissions
server = [
    "commands",       # RegisterCommand
    "database",       # Database.execute/query
    "http",           # HTTP requests
    "file_io",        # Read/write files
    "player_mgmt",    # Kick, ban, teleport
    "entity_mgmt",    # Create/delete entities
    "voice",          # Voice channels
    "acl",            # Permission management
]
client = [
    "nui",            # NUI focus, callbacks
    "input",          # Key binds, controls
    "audio",          # Play sound, radio
    "rendering",      # DrawText, DrawRect
    "natives",        # Native invocation
    "camera",         # Camera control
    "streaming",      # Request models
]

[hooks]
# Lifecycle hooks (relative paths)
on_start = "server/hooks/on_start.lua"
on_stop = "server/hooks/on_stop.lua"
on_reload = "server/hooks/on_reload.lua"
on_player_join = "server/hooks/on_player_join.lua"
on_player_leave = "server/hooks/on_player_leave.lua"
on_resource_start = "server/hooks/on_resource_start.lua"
on_resource_stop = "server/hooks/on_resource_stop.lua"

[nui]
spa = true
dev_server = "http://localhost:5173"
# CSP headers
headers = [
    "Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'",
    "X-Frame-Options: DENY",
    "X-Content-Type-Options: nosniff"
]

[database]
enabled = true
migrations_dir = "migrations"
tables = [
    "players",
    "vehicles",
    "properties",
    "inventory"
]
# Connection pool (overrides server default)
pool_size = 5

[assets]
stream = true
manifest = "assets/manifest.json"
cdn_url = "https://cdn.example.com/my-resource"
# Compression
compress = true
# Preload critical assets
preload = [
    "stream/vehicles/adder.yft",
    "stream/ui/hud.png"
]
```

## Resource Lifecycle

```
LOAD ??? PARSE MANIFEST ??? VALIDATE ??? RESOLVE DEPS ??? INIT ??? START
                                            ???
                                            ???
                                    ???????????????????????????????????????????????????
                                    ???  RUNNING      ???
                                    ???  (hot reload) ???
                                    ???????????????????????????????????????????????????
                                            ???
                                    STOP ??? CLEANUP ??? UNLOAD
```

### Events

| Event | Server | Client | Description |
|-------|--------|--------|-------------|
| `onResourceStart` | ??? | ??? | Resource started |
| `onResourceStop` | ??? | ??? | Resource stopping |
| `onClientResourceStart` | | ??? | Client-side start |
| `onClientResourceStop` | | ??? | Client-side stop |

```lua
-- Server
AddEventHandler('onResourceStart', function(resource)
    if resource == GetCurrentResourceName() then
        print('Resource started!')
        -- Initialize database, load config
    end
end)

-- Client
AddEventHandler('onClientResourceStart', function(resource)
    if resource == GetCurrentResourceName() then
        -- Initialize NUI, request models
    end
end)
```

## Dependencies

### Load Order

1. **Required** ??? Loaded first, must exist
2. **Optional** ??? Loaded if present
3. **This resource** ??? Loaded last

### Circular Dependency Detection

```bash
# Check for cycles
fiverust deps check

# Visualize dependency graph
fiverust deps graph --output deps.svg
```

## Hot Reload

```toml
# In resource.toml
[build]
hot_reload = true
```

```bash
# Development server with hot reload
fiverust dev

# Manual reload
fiverust reload my-resource
```

### What Reloads

- ??? Lua/JS scripts
- ??? NUI assets (HTML/CSS/JS)
- ??? Config files
- ??? Data files
- ??? Rust native code (requires rebuild)
- ??? Streamed assets (requires restart)

## Asset Streaming

```toml
# resource.toml
[assets]
stream = true
manifest = "assets/manifest.json"
cdn_url = "https://cdn.example.com/my-resource"
```

### Manifest Format

```json
{
  "version": "1.0.0",
  "files": [
    { "path": "stream/vehicles/adder.yft", "hash": "sha256:...", "size": 123456 },
    { "path": "stream/ui/hud.png", "hash": "sha256:...", "size": 45678 }
  ]
}
```

### Generate Manifest

```bash
fiverust assets manifest --output assets/manifest.json
fiverust assets upload --cdn https://cdn.example.com
```

## Permissions

### ACL System

```lua
-- Check permission
if PlayerHasPermission(source, 'admin.kick') then
    -- Allow
end

-- Register permission
RegisterPermission('myresource.admin', 'Admin access for myresource')
```

### Default Permissions

| Permission | Description |
|------------|-------------|
| `commands` | RegisterCommand, ExecuteCommand |
| `database` | Database access |
| `http` | HTTP requests |
| `file_io` | File read/write |
| `player_mgmt` | Kick, ban, teleport, spectate |
| `entity_mgmt` | Create/delete vehicles, peds, objects |
| `voice` | Voice channel management |
| `acl` | Permission management |
| `nui` | NUI focus, callbacks |
| `input` | Key binds, control disabling |
| `audio` | Sound playback |
| `rendering` | Draw functions |
| `natives` | Native invocation |
| `camera` | Camera control |
| `streaming` | Model streaming |

## Resource Templates

```bash
# Basic resource
fiverust new my-resource --template resource

# ESX-like framework
fiverust new my-esx --template esx-like

# Game mode
fiverust new my-gamemode --template gamemode

# Library (no client/server)
fiverust new my-lib --template library

# NUI-only (React/Vue/Svelte)
fiverust new my-ui --template nui-react
```

## Packaging & Distribution

```bash
# Build for release
fiverust build --release

# Package as .tar.gz
fiverust package

# Output: my-resource-1.0.0.tar.gz
# Contains: fxmanifest.lua, resource.toml, compiled scripts, assets
```

## Publishing to Registry

```bash
# Login
fiverust login

# Publish
fiverust publish

# Install from registry
fiverust install fiverust/inventory@1.0.0
```

## Best Practices

1. **Use `resource.toml`** for FiveRust features
2. **Keep `fxmanifest.lua`** for FiveM compatibility
3. **Declare all dependencies** explicitly
4. **Use permissions** ??? Principle of least privilege
5. **Version your resources** ??? Semantic versioning
6. **Test hot reload** during development
7. **Generate asset manifests** for production
8. **Write lifecycle hooks** for cleanup

## Next Steps

- [Manifest Reference](./manifest.md) ??? Complete field reference
- [Lifecycle](./lifecycle.md) ??? Detailed lifecycle events
- [Dependencies](./dependencies.md) ??? Dependency resolution
- [Hot Reload](./hot-reload.md) ??? Hot reload internals
- [Assets](./assets.md) ??? Asset streaming deep dive
- [Permissions](./permissions.md) ??? ACL system
- [Examples](./examples.md) ??? Real-world examples

