#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const os = require('os');
const { promisify } = require('util');
const { pipeline } = require('stream');
const tar = require('tar');

// Use dynamic import for node-fetch (ESM module)
let fetch;
(async () => {
  fetch = (await import('node-fetch')).default;
})();

const pipelineAsync = promisify(pipeline);

// Configuration
const GITHUB_REPO = 'yourusername/tailscale-mcp'; // Update with your actual repo
const VERSION = require('../package.json').version;

// Platform and architecture mapping
function getPlatformInfo() {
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
  
  return {
    platform: mappedPlatform,
    arch: mappedArch,
    extension: platform === 'win32' ? '.exe' : ''
  };
}

// Download and extract binary
async function downloadBinary() {
  const { platform, arch, extension } = getPlatformInfo();
  const binaryName = `tailscale-server-${platform}-${arch}${extension}`;
  const tarName = `tailscale-server-${platform}-${arch}.tar.gz`;
  
  // For now, we'll build locally since we don't have GitHub releases set up yet
  console.log('Installing Tailscale MCP server...');
  
  // Create bin directory
  const binDir = path.join(__dirname, '..', 'bin');
  if (!fs.existsSync(binDir)) {
    fs.mkdirSync(binDir, { recursive: true });
  }
  
  const binaryPath = path.join(binDir, binaryName);
  
  // Check if we need to build locally (development mode)
  const serverDir = path.join(__dirname, '..', '..', 'tailscale-server');
  if (fs.existsSync(serverDir)) {
    console.log('Building Tailscale MCP server locally...');
    
    const { spawn } = require('child_process');
    
    return new Promise((resolve, reject) => {
      const buildProcess = spawn('cargo', ['build', '--release'], {
        cwd: serverDir,
        stdio: 'inherit'
      });
      
      buildProcess.on('close', (code) => {
        if (code === 0) {
          // Copy the built binary
          const sourceBinary = path.join(serverDir, 'target', 'release', `tailscale-server${extension}`);
          if (fs.existsSync(sourceBinary)) {
            fs.copyFileSync(sourceBinary, binaryPath);
            fs.chmodSync(binaryPath, 0o755);
            console.log(`✓ Tailscale MCP server installed at ${binaryPath}`);
            resolve();
          } else {
            reject(new Error('Built binary not found'));
          }
        } else {
          reject(new Error(`Build failed with code ${code}`));
        }
      });
      
      buildProcess.on('error', reject);
    });
  }
  
  // If we're in a published package, try to download from releases
  // This would be implemented when you have GitHub releases with pre-built binaries
  console.log('Pre-built binaries not available yet. Please build locally.');
  console.log('Run: cd tailscale-server && cargo build --release');
  
  // For now, create a placeholder that shows an error
  const placeholderScript = `#!/usr/bin/env node
console.error('Tailscale MCP server not built. Please run:');
console.error('cd tailscale-server && cargo build --release');
process.exit(1);
`;
  
  fs.writeFileSync(binaryPath, placeholderScript);
  fs.chmodSync(binaryPath, 0o755);
}

// Main installation function
async function install() {
  try {
    console.log('Setting up Tailscale MCP server...');
    await downloadBinary();
    console.log('✓ Installation complete!');
    console.log('');
    console.log('Usage:');
    console.log('  npx @tailscale/mcp-server --help');
    console.log('  bunx @tailscale/mcp-server --transport sse --sse-addr 127.0.0.1:8080');
    console.log('');
  } catch (error) {
    console.error('Installation failed:', error.message);
    process.exit(1);
  }
}

// Only run if this script is executed directly
if (require.main === module) {
  install();
}

module.exports = { install };