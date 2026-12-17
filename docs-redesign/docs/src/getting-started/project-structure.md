# Project Structure

Understand the generated FiveRust project layout.

## Overview

```
my-resource/
????????? Cargo.toml              # Workspace & dependencies
????????? fxmanifest.lua          # FiveM-compatible manifest (required)
????????? resource.toml           # FiveRust extended manifest
????????? client/                 # Client-side scripts
???   ????????? main.lua
???   ????????? ...
????????? server/                 # Server-side scripts
???   ????????? main.lua
???   ????????? ...
????????? shared/                 # Shared (client + server)
???   ????????? utils.lua
????????? ui/                     # NUI (Web UI) assets
???   ????????? index.html
???   ????????? styles.css
???   ????????? app.js
????????? data/                   # Game data files
???   ????????? vehicles.meta
???   ????????? handling.meta
????????? config/                 # Configuration files
???   ????????? config.lua
????????? stream/                 # Streamed assets (auto-sent to clients)
???   ????????? *.yft, *.ydr, .awc
???   ????????? ...
????????? tests/                  # Test files
???   ????????? test_client.lua
???   ????????? test_server.lua
????????? locales/                # Translations
???   ????????? en.json
???   ????????? fr.json
????????? target/                 # Build output (gitignored)
    ????????? debug/release/
```

## File Purposes

### `Cargo.toml` ??? Rust Workspace

```toml
[package]
name = "my-resource"
version = "0.1.0"
edition = "2021"
license = "MIT"
repository = "https://github.com/you/my-resource"

[dependencies]
fiverust-sdk = { path = "../../../rust-sdk" }
# Or from registry:
# fiverust-sdk = "0.1"

[lib]
crate-type = ["cdylib", "rlib"]
name = "my_resource"
```

### `fxmanifest.lua` ??? FiveM Compatibility

```lua
fx_version 'cerulean'
game 'gta5'
author 'Your Name'
description 'My FiveRust Resource'
version '0.1.0'

-- Client scripts
client_scripts {
    'client/main.lua',
}

-- Server scripts
server_scripts {
    'server/main.lua',
}

-- Shared scripts
shared_scripts {
    'shared/utils.lua',
}

-- NUI
ui_page 'ui/index.html'
files {
    'ui/index.html',
    'ui/styles.css',
    'ui/app.js',
}

-- Data files
files {
    'data/vehicles.meta',
    'data/handling.meta',
}

-- Streaming
data_file 'VEHICLE_METADATA_FILE' 'data/vehicles.meta'
data_file 'HANDLING_FILE' 'data/handling.meta'
```

### `resource.toml` ??? FiveRust Extensions

```toml
[resource]
name = "my-resource"
version = "0.1.0"
description = "My FiveRust Resource"
authors = ["Your Name"]
license = "MIT"
repository = "https://github.com/you/my-resource"
category = "gamemode"
tags = ["roleplay", "framework"]

[build]
rust_crate = "my_resource"
rust_profile = "release"
hot_reload = true

[dependencies]
# Other FiveRust resources
required = []
optional = ["fiverust-core", "fiverust-inventory"]

[permissions]
# Resource permissions
server = ["commands", "database", "http"]
client = ["nui", "input", "audio"]

[hooks]
# Lifecycle hooks
on_start = "server/hooks/on_start.lua"
on_stop = "server/hooks/on_stop.lua"
on_reload = "server/hooks/on_reload.lua"

[nui]
spa = true
dev_server = "http://localhost:5173"
```

## Directory Details

### `client/` ??? Client-Side Only

Scripts running on player's game client:
- Native invocation
- NUI management
- Input handling
- Rendering
- Local state

```lua
-- client/main.lua
local Player = require('shared.utils').Player

RegisterNetEvent('my-resource:client:notify')
AddEventHandler('my-resource:client:notify', function(message)
    -- Client-only: show notification
    lib.notify({ title = 'FiveRust', description = message, type = 'info' })
end)
```

### `server/` ??? Server-Side Only

Scripts running on the game server:
- Database operations
- Player management
- Authority logic
- HTTP requests
- Scheduled tasks

```lua
-- server/main.lua
local Database = require('fiverust.database')

RegisterNetEvent('my-resource:server:savePosition')
AddEventHandler('my-resource:server:savePosition', function(coords)
    local src = source
    Database.execute('UPDATE players SET position = ? WHERE id = ?', 
        { json.encode(coords), GetPlayerIdentifier(src) })
end)
```

### `shared/` ??? Shared Code

Code running on both client and server:
- Utilities
- Constants
- Validation
- Type definitions

```lua
-- shared/utils.lua
local Utils = {}

function Utils.trim(str)
    return str:match('^%s*(.-)%s*$')
end

function Utils.round(num, decimals)
    local mult = 10 ^ (decimals or 0)
    return math.floor(num * mult + 0.5) / mult
end

return Utils
```

### `ui/` ??? NUI (React/Vue/Svelte/Vanilla)

Web-based UI using CEF (Chromium Embedded Framework):

```
ui/
????????? index.html          # Entry point
????????? styles.css          # Styles
????????? app.js              # Vanilla JS entry
????????? components/         # Vue/React/Svelte components
????????? stores/             # State management
????????? assets/             # Images, fonts
```

**Communication:**

```javascript
// ui/app.js (Client ??? Lua)
window.addEventListener('message', (event) => {
    const { action, data } = event.data;
    if (action === 'openMenu') openMenu(data);
});

// Send to Lua
function closeMenu() {
    window.parent.postMessage({ action: 'closeMenu' }, '*');
}

// Lua side (client/main.lua)
RegisterNUICallback('closeMenu', (data, cb) => {
    SetNuiFocus(false, false);
    cb('ok');
})
```

### `data/` ??? Game Data Files

GTA V meta files for vehicles, weapons, handling:
- `vehicles.meta` ??? Vehicle definitions
- `handling.meta` ??? Physics handling
- `weapons.meta` ??? Weapon stats
- `shop_controller.meta` ??? Shop items

### `stream/` ??? Streamed Assets

Assets automatically downloaded by clients:
- Models (`.yft`, `.ydr`)
- Textures (`.ytd`)
- Audio (`.awc`, `.oac`)
- Collision (`.ybn`, `.ycd`)

**Naming convention:** `stream/<resource_name>_<asset>.<ext>`

### `config/` ??? Configuration

```lua
-- config/config.lua
Config = {
    Debug = false,
    Locale = 'en',
    
    Commands = {
        Enabled = true,
        Prefix = '/'
    },
    
    Database = {
        Host = 'localhost',
        Port = 3306,
        Name = 'fiverust',
        User = 'fiverust',
        Password = 'changeme'
    },
    
    Features = {
        Inventory = true,
        Vehicles = true,
        Jobs = true
    }
}
```

### `locales/` ??? Translations

```json
// locales/en.json
{
    "commands": {
        "hello": "Say hello",
        "pos": "Show your position"
    },
    "notifications": {
        "welcome": "Welcome to FiveRust!",
        "position": "Your position: {x}, {y}, {z}"
    }
}
```

```json
// locales/fr.json
{
    "commands": {
        "hello": "Dire bonjour",
        "pos": "Afficher votre position"
    },
    "notifications": {
        "welcome": "Bienvenue sur FiveRust !",
        "position": "Votre position : {x}, {y}, {z}"
    }
}
```

## Build Output

```
target/
????????? debug/
???   ????????? my_resource.dll/so      # Development build
????????? release/
    ????????? my_resource.dll/so      # Production build
```

## .gitignore

```gitignore
# Build output
target/
*.dll
*.so
*.pdb

# IDE
.vscode/
.idea/
*.swp

# OS
.DS_Store
Thumbs.db

# Logs
*.log
logs/

# Local config
config/local.lua
.env
```

## Next Steps

- [Configuration](./configuration.md) ??? Configure your resource
- [Resources Guide](../resources/README.md) ??? Manifest, lifecycle, dependencies
- [Scripting Guide](../scripting/README.md) ??? Lua, JS, Rust, C#

