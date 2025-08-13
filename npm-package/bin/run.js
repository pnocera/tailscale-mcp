#!/usr/bin/env node

const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');
const os = require('os');

// Determine the binary name based on platform
function getBinaryName() {
  const platform = os.platform();
  const arch = os.arch();
  
  const platformMap = {
    'darwin': 'macos',
    'linux': 'linux',
    'win32': 'windows'
  };
  
  const archMap = {
    'x64': 'x86_64',
    'arm64': 'aarch64'
  };
  
  const mappedPlatform = platformMap[platform] || platform;
  const mappedArch = archMap[arch] || arch;
  
  const binaryName = `tailscale-server-${mappedPlatform}-${mappedArch}`;
  return platform === 'win32' ? `${binaryName}.exe` : binaryName;
}

// Get the path to the binary
function getBinaryPath() {
  const binaryName = getBinaryName();
  const binaryPath = path.join(__dirname, '..', 'bin', binaryName);
  
  if (!fs.existsSync(binaryPath)) {
    console.error(`Error: Binary not found at ${binaryPath}`);
    console.error('Please run: npm install');
    process.exit(1);
  }
  
  return binaryPath;
}

// Main execution
function main() {
  const binaryPath = getBinaryPath();
  
  // Make sure binary is executable on Unix-like systems
  if (os.platform() !== 'win32') {
    try {
      fs.chmodSync(binaryPath, 0o755);
    } catch (err) {
      // Ignore permission errors
    }
  }
  
  // Get command line arguments (skip node and script name)
  const args = process.argv.slice(2);
  
  // If running via npx/bunx without args, show help
  if (args.length === 0) {
    args.push('--help');
  }
  
  // Spawn the Rust binary with stdio transport by default
  const child = spawn(binaryPath, args, {
    stdio: 'inherit',
    env: {
      ...process.env,
      // Ensure RUST_LOG is set for debugging if needed
      RUST_LOG: process.env.RUST_LOG || 'info'
    }
  });
  
  // Handle process termination
  child.on('error', (err) => {
    console.error('Failed to start Tailscale MCP server:', err);
    process.exit(1);
  });
  
  child.on('exit', (code) => {
    process.exit(code || 0);
  });
  
  // Forward signals to the child process
  process.on('SIGINT', () => {
    child.kill('SIGINT');
  });
  
  process.on('SIGTERM', () => {
    child.kill('SIGTERM');
  });
}

// Check if this is being run as an MCP server (stdio mode)
if (process.argv.includes('--stdio') || process.argv.length === 2) {
  // Running in stdio mode for MCP
  main();
} else {
  // Show available options
  main();
}