# Quick Start

Create and run your first FiveRust project in 5 minutes.

## Create a New Project

```bash
# Create a new resource project
fiverust new my-first-resource --template resource

# Or create a full game mode
fiverust new my-gamemode --template gamemode

# Or an ESX-like framework
fiverust new my-esx-server --template esx-like
```

## Project Structure

```
my-first-resource/
????????? Cargo.toml              # Rust workspace config
????????? fxmanifest.lua          # FiveM-compatible manifest
????????? resource.toml           # FiveRust extended manifest
????????? client/
???   ????????? main.lua            # Client-side Lua script
????????? server/
???   ????????? main.lua            # Server-side Lua script
????????? shared/
???   ????????? utils.lua           # Shared utilities
????????? ui/
???   ????????? index.html          # NUI HTML
???   ????????? styles.css          # NUI styles
???   ????????? app.js              # NUI JavaScript
????????? data/
???   ????????? vehicles.meta       # Vehicle data
???   ????????? handling.meta       # Handling data
????????? config/
???   ????????? config.lua          # Resource configuration
????????? tests/
    ????????? test_client.lua
    ????????? test_server.lua
```

## Build the Resource

```bash
cd my-first-resource

# Build for development (fast, with debug symbols)
fiverust build

# Build for release (optimized)
fiverust build --release
```

## Run the Development Server

```bash
# Start server with hot-reload
fiverust dev

# Or run server and client separately
fiverust run server
fiverust run client
```

The development server provides:
- **Hot reload** on file changes
- **Live logs** with colored output
- **Resource manager UI** at `http://localhost:30120`
- **Debug endpoints** for profiling

## Test Your Resource

1. Start GTA V
2. Open FiveRust client (or connect via `localhost:30120`)
3. Your resource loads automatically

### Verify in Console

```lua
-- In client/main.lua
print("^2[my-first-resource] Client loaded!^0")

-- In server/main.lua
print("^2[my-first-resource] Server loaded!^0")
```

Check the server console for the colored output.

## Make a Change

Edit `client/main.lua`:

```lua
-- Add a command
RegisterCommand('hello', function()
    print('Hello from FiveRust!')
    TriggerEvent('chat:addMessage', {
        args = {'FiveRust', 'Hello World!'}
    })
end, false)
```

Save the file ??? The resource **hot-reloads instantly**. Type `/hello` in game chat.

## Package for Distribution

```bash
# Create a .tar.gz package
fiverust package

# Output: my-first-resource-0.1.0.tar.gz
# Ready to upload to your server
```

## Publish to Registry (Optional)

```bash
# Login to registry
fiverust login

# Publish
fiverust publish
```

## Next Steps

- [Project Structure](./project-structure.md) ??? Understand the generated files
- [Configuration](./configuration.md) ??? Configure your resource
- [Scripting Guide](../scripting/README.md) ??? Learn Lua, JS, and Rust scripting
- [CLI Reference](../cli/README.md) ??? All available commands

## Common Issues

| Issue | Solution |
|-------|----------|
| Resource not loading | Check `fxmanifest.lua` syntax |
| Hot reload not working | Ensure `fiverust dev` is running |
| Build fails | Run `fiverust doctor` to check setup |
| Client won't connect | Verify firewall allows port 30120 |

