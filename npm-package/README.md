# Tailscale MCP Server

A Model Context Protocol (MCP) server that provides AI assistants with secure access to Tailscale API operations.

## Quick Start

```bash
# Using npx (no installation required)
npx @tailscale/mcp-server --help

# Using bun
bunx @tailscale/mcp-server --help

# Install globally
npm install -g @tailscale/mcp-server
tailscale-mcp --help
```

## Usage

### STDIO Mode (Default)
Perfect for direct integration with MCP clients like Cursor or VS Code:

```bash
npx @tailscale/mcp-server
```

### HTTP/SSE Mode
Ideal for web-based clients or remote access:

```bash
npx @tailscale/mcp-server --transport sse --sse-addr 127.0.0.1:8080
```

### Configuration File
Create a `server.toml` file:

```toml
transport = "sse"
sse_addr = "127.0.0.1:8080"
api_url = "https://api.tailscale.com/api/v2/"
log_dir = "./logs"
```

Then run:
```bash
npx @tailscale/mcp-server --config-file server.toml
```

## Features

- **60+ Tailscale API endpoints** exposed as MCP tools
- **Device Management**: List, authorize, delete, and configure devices
- **User Management**: Invite, approve, suspend, and manage users  
- **DNS Configuration**: Manage nameservers, search paths, and split DNS
- **Policy Management**: Upload and validate ACL policies
- **Webhook Management**: Create, update, and test webhooks
- **Audit Logging**: Access configuration and network flow logs

## MCP Client Configuration

### Cursor/VS Code
Add to your MCP settings:

```json
{
  "mcpServers": {
    "tailscale": {
      "command": "npx",
      "args": ["@tailscale/mcp-server"]
    }
  }
}
```

### Claude Desktop
Add to your claude_desktop_config.json:

```json
{
  "mcpServers": {
    "tailscale": {
      "command": "npx",
      "args": ["@tailscale/mcp-server"]
    }
  }
}
```

## Authentication

Set your Tailscale API key as an environment variable:

```bash
export TAILSCALE_API_KEY="tskey-api-xxxxx"
```

Or pass it via the API URL:
```bash
npx @tailscale/mcp-server --api-url "https://tskey-api-xxxxx@api.tailscale.com/api/v2/"
```

## Available Tools

The server exposes all major Tailscale API operations as MCP tools:

- `list_tailnet_devices` - List all devices in your tailnet
- `get_device` - Get detailed device information
- `authorize_device` - Authorize a new device
- `delete_device` - Remove a device
- `set_device_tags` - Update device tags
- `list_users` - List tailnet users
- `create_user_invites` - Invite new users
- `get_policy_file` - Get current ACL policy
- `set_policy_file` - Update ACL policy
- `list_webhooks` - List configured webhooks
- `create_webhook` - Create new webhook
- And many more...

## Command Line Options

```
Options:
  -t, --transport <TRANSPORT>              Transport [default: stdio] [possible values: stdio, sse]
      --sse-addr <SSE_ADDR>                SSE bind address [default: 127.0.0.1:8080]  
      --sse-keep-alive <SSE_KEEP_ALIVE>    Keep-alive interval [default: 30]
      --log-dir <LOG_DIR>                  Log directory [default: logs]
      --api-url <API_URL>                  Tailscale API URL [default: https://api.tailscale.com/api/v2/]
  -c, --config-file <CONFIG_FILE>          TOML configuration file
  -h, --help                               Print help
  -V, --version                            Print version
```

## Requirements

- Node.js 16+ or Bun
- Valid Tailscale API key
- Network access to api.tailscale.com

## Security

This server includes built-in security features:
- Input validation and sanitization
- Secure error handling that doesn't leak details
- Structured JSON logging to prevent injection
- Graceful shutdown with proper cleanup

## License

MIT License