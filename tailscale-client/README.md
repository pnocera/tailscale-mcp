# tailscale-client



## Features

- 🎯 **Interactive REPL** - Explore and test MCP servers interactively
- 🤖 **Headless Mode** - Automate MCP operations for CI/CD and scripting
- 💾 **Configuration Management** - SQLite-based server profiles and preferences
- 📊 **Resource Caching** - SQLite-powered caching with analytics
- 📈 **Session History** - Track tool usage and performance metrics
- 🔄 **Multi-Server Support** - Save and switch between server profiles
- 🚫 **Server Control** - Enable/disable servers and manage tool permissions
- 🔒 **Security** - Built-in protection against modern attacks

## Security Features

This client includes security features:

- **Input Validation**: All user inputs are validated against SQL injection, command injection, and path traversal
- **Emoji Jailbreak Protection**: Detects and blocks emoji-based prompt injection attempts
- **Unicode Security**: Prevents zero-width character attacks and homograph attacks
- **JSON Validation**: Protects against JSON bombs with depth and size limits
- **Secure Database**: All queries use parameterized statements
- **URL Validation**: SSE URLs are validated to prevent dangerous schemes

## Installation

```bash
cargo build --release
```

## Usage

### Interactive Mode (Default)

Start with a direct server path:
```bash
tailscale_client --server /path/to/mcp-server
```

Use a saved server profile:
```bash
tailscale_client --profile my-server
```

Use the default server:
```bash
tailscale_client
```

### Server Management

Server profiles support fine-grained control over MCP server behavior:
- **disabled**: Prevents all connections to the server until re-enabled
- **always_allowed**: Tools that bypass approval prompts for faster workflows
- **disabled_tools**: Tools that are blocked from being called on this server

Add a server profile:
```bash
# Basic usage with positional arguments
tailscale_client server add my-server /path/to/server arg1 arg2 \
  --description "My MCP server" \
  --set-default

# With SSE transport
tailscale_client server add web-server https://api.example.com/mcp \
  --transport sse \
  --description "Web-based MCP server"

# With environment variables and disabled tools
tailscale_client server add custom-server /path/to/server \
  --env '{"API_KEY": "secret"}' \
  --disabled-tools "dangerous-tool,debug-tool" \
  --timeout 30

# Add a disabled server (won't be used until re-enabled)
tailscale_client server add backup-server /path/to/server \
  --disabled \
  --description "Backup server - currently disabled"

# Add server with always-allowed tools (bypass approval prompts)
tailscale_client server add github-server /path/to/server \
  --always-allowed "list_issues,get_issue,list_pull_requests" \
  --disabled-tools "merge_pull_request,delete_repository" \
  --description "GitHub MCP server with restricted permissions"
```

List server profiles:
```bash
tailscale_client server list
```

Get server details:
```bash
tailscale_client server get my-server
```

Set default server:
```bash
tailscale_client server set-default my-server
```

Remove a server:
```bash
tailscale_client server remove my-server
```

Add server from JSON:
```bash
tailscale_client server add-json my-server '{
  "command": "/path/to/server",
  "args": ["arg1", "arg2"],
  "transport": "sse",
  "timeout": 30,
  "disabled": false,
  "always_allowed": ["safe_tool_1", "safe_tool_2"],
  "disabled_tools": ["dangerous_tool"],
  "environment": {"API_KEY": "secret"}
}'
```

Export configuration:
```bash
tailscale_client server export > servers.json
```

Import configuration:
```bash
tailscale_client server import servers.json
```

### Headless Mode (Automation)

Run a tool with the `run` command:
```bash
# Using a direct server path
tailscale_client run tool-name --args '{"param": "value"}' --server /path/to/server

# Using a saved profile
tailscale_client run tool-name --args '{"param": "value"}' --profile my-server

# Using the default server
tailscale_client run tool-name --args '{"param": "value"}'

# Without arguments
tailscale_client run tool-name --server /path/to/server
```

The run command will:
- Connect to the specified MCP server
- Call the specified tool with the provided arguments
- Print the result as JSON to stdout
- Exit with appropriate status codes (0 for success, non-zero for errors)


### Server-Sent Events (SSE) Transport

The client supports connecting to MCP servers via SSE transport for web-based servers:

```bash
# Connect to an SSE server in interactive mode
tailscale_client --transport sse --sse-url https://api.example.com/mcp

# Use SSE transport in headless mode
tailscale_client run tool-name --args '{"param": "value"}' \
  --transport sse \
  --sse-url https://api.example.com/mcp

# Configure SSE transport in server profiles
tailscale_client server add web-server https://api.example.com/mcp \
  --transport sse \
  --description "Web-based MCP server"
```

The SSE transport automatically handles:
- Connection to `/sse` endpoint for event stream
- POST requests to `/message` endpoint for client messages
- Automatic reconnection with exponential backoff
- Full MCP protocol support over HTTP
- Support for both interactive and headless modes

When using SSE transport with profiles, the command field should contain the base URL (without `/sse` or `/message` suffixes).

### REPL Commands

When in interactive mode, these commands are available:

- `help` or `h` - Show available commands
- `tools` or `t` - List available tools
- `call <tool> <args>` or `c` - Call a tool with JSON arguments
- `resources` or `r` - List available resources
- `get <uri>` or `g` - Get a specific resource
- `prompts` or `p` - List available prompts
- `prompt <name>` - Get a specific prompt
- `status` or `s` - Show connection status
- `quit` or `q` - Exit the REPL

## Configuration Files

Configuration is stored in SQLite databases:

- **Config Database**: `~/.config/agenterra/tailscale-client_config.db`
  - Server profiles (with transport, environment, disabled tools)
  - User preferences  
  - Session history

- **Cache Database**: `~/.cache/agenterra/tailscale-client_cache.db`
  - Cached resources
  - Cache analytics
  - Performance metrics

## Environment Variables

- `AGENTERRA_OUTPUT_DIR` - Override default output directory
- `AGENTERRA_TEMPLATE_DIR` - Override template directory
- `RUST_LOG` - Set logging level (e.g., `debug`, `info`, `warn`)
- `MOCK_SERVER_PATH` - Path to mock MCP server for testing

## Exit Codes

For scripting and automation:

- `0` - Success
- `1` - Connection failed
- `2` - Tool call failed
- `3` - Invalid arguments
- `4` - Configuration error
- `255` - Unknown error

## Examples

### Automation Script

```bash
#!/bin/bash
# Get server details
tailscale_client server get my-server

# Run a tool and check result
if tailscale_client run process-data --args '{"file": "data.csv"}' --profile my-server; then
    echo "Processing succeeded"
else
    echo "Processing failed with code $?"
fi
```

### CI/CD Integration

```yaml
# GitHub Actions example
- name: Run MCP Tools
  run: |
    tailscale_client server add ci-server ${{ secrets.MCP_SERVER_PATH }} \
      --transport stdio \
      --set-default
    
    tailscale_client run list-tools --profile ci-server
    tailscale_client run deploy --args '{"version": "${{ github.sha }}"}' --profile ci-server
```

## Advanced Features

### Resource Caching

The client includes an SQLite-powered resource cache with connection pooling:

- **Connection Pool**: 1-10 connections with 5-minute lifetime
- **Cache TTL**: Configurable per resource (default: 1 hour)
- **Analytics**: Track hit rates, access patterns, and performance
- **Auto-cleanup**: Expired resources cleaned up automatically

### Session Tracking

All client sessions are tracked in the configuration database:

- Tool call history with arguments and results
- Performance metrics (duration, success/failure)
- Error tracking and debugging information
- Session analytics for usage patterns

## Development

### Testing

Run tests:
```bash
cargo test
```

#### Testing

This client includes comprehensive tests that can run without external dependencies.

**Unit Tests**

Run the core functionality tests:

```bash
cargo test --lib
```

**Integration Tests**

The integration tests verify client behavior with mock configurations:

```bash
cargo test test_client_with_mock_server --features test-utils -- --nocapture
```

**Custom Mock Server**

You can point to your own MCP server for testing:

```bash
MOCK_SERVER_PATH=/path/to/your/mcp/server cargo test test_client_with_mock_server --features test-utils -- --nocapture
```

**Test Coverage**

The tests verify:
- Connection management and configuration
- Tool permission handling (disabled/allowed tools)  
- Configuration validation
- Error handling scenarios
- Database operations

**Zero External Dependencies**

All tests use mock configurations and don't require external servers or Python.

### Building

Build with all features:
```bash
cargo build --release --all-features
```

Run with verbose logging:
```bash
RUST_LOG=debug tailscale_client --server /path/to/server
```

Format code:
```bash
cargo fmt
```

Lint code:
```bash
cargo clippy
```

## Project Structure

```
tailscale-client/
├── Cargo.toml              # Rust project manifest
├── src/
│   ├── api/                 # MCP protocol API types
│   │   ├── mod.rs           # API module exports
│   │   └── resource.rs      # Resource content types
│   ├── application/         # Application logic layer
│   │   ├── auth.rs          # Authentication configuration
│   │   ├── config.rs        # Configuration management
│   │   ├── registry.rs      # Tool registry for tracking
│   │   ├── session_manager.rs # Session management
│   │   ├── validation.rs    # Input validation
│   │   └── validation_config.rs # Validation configuration
│   ├── cli/                 # Command-line interface
│   │   ├── args.rs          # CLI argument parsing
│   │   ├── config.rs        # CLI configuration
│   │   ├── headless.rs      # Non-interactive mode
│   │   ├── interactive.rs   # Interactive mode
│   │   └── runner.rs        # CLI execution logic
│   ├── domain/              # Domain models and business logic
│   │   ├── capabilities.rs  # MCP capability discovery
│   │   ├── client.rs        # Core MCP client implementation
│   │   ├── connection.rs    # Connection management
│   │   └── operations.rs    # MCP operations
│   ├── infrastructure/      # Infrastructure layer
│   │   ├── cache/           # Resource caching system
│   │   │   └── resource_cache.rs # SQLite-powered caching
│   │   ├── database/        # Database infrastructure
│   │   │   ├── manager.rs   # Database connection management
│   │   │   └── migrations.rs # Database schema migrations
│   │   ├── error.rs         # Error handling and types
│   │   └── transport.rs     # Transport layer (STDIO/SSE)
│   ├── ui/                  # User interface components
│   │   ├── headless.rs      # Headless/automation interface
│   │   └── repl.rs          # Interactive REPL interface
│   ├── lib.rs               # Library entry point
│   └── main.rs              # Application entry point
├── validation.toml.example  # Example validation configuration
└── README.md                # Project documentation
```

The structure follows clean architecture principles:

- **`api/`** - MCP protocol types and resource handling
- **`application/`** - Business logic including security validation and configuration
- **`cli/`** - Command-line interface with interactive and headless modes
- **`domain/`** - Core business entities and MCP client logic
- **`infrastructure/`** - External concerns like database, caching, and transport
- **`ui/`** - User interface implementations (REPL and headless)

Key features include security validation, SQLite-powered resource caching with analytics, and comprehensive configuration management.

## Dependencies

### Core Dependencies
- **rmcp**: Official MCP protocol SDK
- **tokio**: Async runtime
- **clap**: Command-line argument parsing
- **rustyline**: Interactive REPL

### Storage & Configuration
- **rusqlite**: SQLite database engine
- **r2d2**: Connection pooling
- **chrono**: Date/time handling
- **uuid**: Unique identifiers

### Serialization & Security
- **serde**: Serialization framework
- **serde_json**: JSON support
- **zeroize**: Secure memory handling
- **base64-simd**: Fast base64 encoding

## Publishing Limitation

⚠️ **Important**: This project uses git dependencies and cannot be published to crates.io in its current form.

The `rmcp` dependency is referenced directly from the official ModelContextProtocol GitHub repository. To publish to crates.io:

1. Wait for an official `rmcp` release on crates.io
2. Or vendor the dependencies locally
3. Or use alternative MCP implementations

## License

MIT License

## Contributing

Contributions are welcome! Please submit pull requests or open issues.