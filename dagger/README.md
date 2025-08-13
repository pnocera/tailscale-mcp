# Dagger Build Pipeline for Tailscale Server

This Dagger pipeline builds the `tailscale-server` MCP server for multiple platforms and saves the artifacts to the `npm-package/bin` directory.

## Prerequisites

- [Dagger CLI](https://docs.dagger.io/install) installed
- Go 1.21+ installed
- Docker running

## Installation

```bash
cd dagger
go mod download
```

## Usage

### Build all platforms

```bash
cd dagger
go run main.go
```

Or using Dagger CLI:

```bash
cd dagger
dagger run go run main.go
```

## Supported Platforms

The pipeline builds for the following platforms:

- `linux-x64` (Linux AMD64)
- `linux-arm64` (Linux ARM64)
- `darwin-x64` (macOS Intel)
- `darwin-arm64` (macOS Apple Silicon)
- `win32-x64` (Windows AMD64)

## Output

Built binaries are saved to `npm-package/bin/` with the following naming convention:
- `tailscale-server-linux-x64`
- `tailscale-server-linux-arm64`
- `tailscale-server-darwin-x64`
- `tailscale-server-darwin-arm64`
- `tailscale-server-win32-x64.exe`

## How it Works

1. Sets up a Rust build environment with cross-compilation tools
2. Builds the `tailscale-server` binary for each target platform
3. Exports the compiled binaries to the `npm-package/bin` directory
4. Sets appropriate executable permissions

## Troubleshooting

If you encounter issues:

1. Ensure Docker is running
2. Check that you have sufficient disk space
3. Verify the Rust project builds locally: `cd ../tailscale-server && cargo build --release`
4. Check Dagger logs for detailed error messages

## Cross-Compilation Notes

- Linux ARM64: Uses `aarch64-linux-gnu-gcc` toolchain
- Windows: Uses `mingw-w64` toolchain
- macOS: Requires additional setup for true cross-compilation (currently uses rust targets)