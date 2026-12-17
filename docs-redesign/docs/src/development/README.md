# Development

Guidelines and tools for contributing to FiveRust.

## Quick Start

```bash
# Clone repo
git clone https://github.com/RetrozDev/FiveRust.git
cd FiveRust

# Install dependencies
cargo install mdbook mdbook-mermaid

# Build docs locally
cd docs && mdbook serve
```

## Code Style

- **Rust**: `rustfmt` + `clippy` (see [Code Style](code-style.md))
- **Lua**: `stylua` + `selene`
- **JavaScript**: `prettier` + `eslint`
- **C#**: `dotnet format`

## Testing

See [Testing](testing.md) for unit, integration, and e2e testing.

## Debugging

See [Debugging](debugging.md) for logging, profiling, and remote debugging.

## Profiling

See [Profiling](profiling.md) for CPU, memory, and network profiling.

## Contributing

See [Contributing](contributing.md) for PR process, commit conventions, and review guidelines.

## Architecture

FiveRust follows a modular architecture:

```
fiverust/
????????? fiverust-server/      # Core server
????????? fiverust-client/      # Client injection
????????? fiverust-sdk/         # Rust SDK
????????? fiverust-cli/         # CLI tool
????????? fiverust-common/      # Shared types
????????? resources/            # Built-in resources
```

## Sections

- [Contributing](contributing.md)
- [Code Style](code-style.md)
- [Testing](testing.md)
- [Debugging](debugging.md)
- [Profiling](profiling.md)

