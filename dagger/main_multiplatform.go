package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"runtime"

	"dagger.io/dagger"
)

type Platform struct {
	OS   string
	Arch string
	Name string
}

func main() {
	ctx := context.Background()

	// Initialize Dagger client
	client, err := dagger.Connect(ctx, dagger.WithLogOutput(os.Stderr))
	if err != nil {
		log.Fatal(err)
	}
	defer client.Close()

	// Get the project root directory (parent of dagger/)
	projectRoot, err := filepath.Abs("..")
	if err != nil {
		log.Fatal(err)
	}

	// Load the project directory
	src := client.Host().Directory(projectRoot, dagger.HostDirectoryOpts{
		Exclude: []string{
			"target/",
			"node_modules/",
			".git/",
			"*.db",
			"dagger/",
			"npm-package/bin/",
		},
	})

	// Create output directory for binaries
	outputDir := filepath.Join(projectRoot, "npm-package", "bin")
	if err := os.MkdirAll(outputDir, 0755); err != nil {
		log.Fatal(err)
	}

	// Determine which platforms to build based on host OS
	var platforms []Platform
	
	switch runtime.GOOS {
	case "linux":
		// On Linux, we can build for Linux (native and cross-compile to ARM) and Windows (cross-compile)
		platforms = []Platform{
			{OS: "linux", Arch: "amd64", Name: "linux-x64"},
			{OS: "linux", Arch: "arm64", Name: "linux-arm64"},
			{OS: "windows", Arch: "amd64", Name: "win32-x64"},
		}
	case "darwin":
		// On macOS, build for macOS platforms
		platforms = []Platform{
			{OS: "darwin", Arch: "amd64", Name: "darwin-x64"},
			{OS: "darwin", Arch: "arm64", Name: "darwin-arm64"},
		}
	default:
		// Default to Linux x64 only
		platforms = []Platform{
			{OS: "linux", Arch: "amd64", Name: "linux-x64"},
		}
	}

	fmt.Printf("Building for %d platforms from %s host...\n\n", len(platforms), runtime.GOOS)

	// Build each platform
	for _, platform := range platforms {
		if err := buildPlatform(ctx, client, src, platform, outputDir); err != nil {
			log.Printf("❌ Failed to build %s: %v", platform.Name, err)
		} else {
			fmt.Printf("✅ Built %s\n", platform.Name)
		}
	}

	fmt.Printf("\n🎉 Build completed! Artifacts saved to: %s\n", outputDir)
}

func buildPlatform(ctx context.Context, client *dagger.Client, src *dagger.Directory, platform Platform, outputDir string) error {
	fmt.Printf("Building for %s...\n", platform.Name)

	// Base container setup
	container := client.Container().
		From("rust:latest").
		WithMountedDirectory("/app", src).
		WithWorkdir("/app/tailscale-server")

	// Platform-specific setup
	switch platform.OS {
	case "linux":
		container = setupLinuxBuild(container, platform)
	case "windows":
		container = setupWindowsBuild(container, platform)
	case "darwin":
		container = setupDarwinBuild(container, platform)
	}

	// Build the binary
	target := getRustTarget(platform)
	binaryName := getBinaryName(platform)

	container = container.
		WithEnvVariable("CARGO_TARGET_DIR", "/app/target").
		WithEnvVariable("RUST_BACKTRACE", "1").
		WithExec([]string{
			"cargo", "build",
			"--release",
			"--target", target,
		})

	// Export the binary
	binary := container.File(fmt.Sprintf("/app/target/%s/release/%s", target, binaryName))
	
	// Export to host
	outputPath := filepath.Join(outputDir, fmt.Sprintf("tailscale-server-%s%s", platform.Name, getExtension(platform)))
	if _, err := binary.Export(ctx, outputPath); err != nil {
		return err
	}

	// Make the binary executable (for Unix-like systems)
	if platform.OS != "windows" {
		if err := os.Chmod(outputPath, 0755); err != nil {
			return fmt.Errorf("failed to set executable permission: %v", err)
		}
	}

	return nil
}

func setupLinuxBuild(container *dagger.Container, platform Platform) *dagger.Container {
	// Install common Linux build dependencies
	container = container.
		WithExec([]string{"apt-get", "update"}).
		WithExec([]string{"apt-get", "install", "-y", "pkg-config", "libssl-dev"})

	// Add Rust targets
	if platform.Arch == "amd64" {
		container = container.WithExec([]string{"rustup", "target", "add", "x86_64-unknown-linux-gnu"})
	} else if platform.Arch == "arm64" {
		container = container.
			WithExec([]string{"apt-get", "install", "-y", "gcc-aarch64-linux-gnu", "g++-aarch64-linux-gnu"}).
			WithExec([]string{"rustup", "target", "add", "aarch64-unknown-linux-gnu"}).
			WithEnvVariable("CC", "aarch64-linux-gnu-gcc").
			WithEnvVariable("CXX", "aarch64-linux-gnu-g++").
			WithEnvVariable("AR", "aarch64-linux-gnu-ar").
			WithEnvVariable("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER", "aarch64-linux-gnu-gcc")
	}

	return container
}

func setupWindowsBuild(container *dagger.Container, platform Platform) *dagger.Container {
	return container.
		WithExec([]string{"apt-get", "update"}).
		WithExec([]string{"apt-get", "install", "-y", "pkg-config", "libssl-dev"}).
		WithExec([]string{"apt-get", "install", "-y", "gcc-mingw-w64-x86-64", "g++-mingw-w64-x86-64"}).
		WithExec([]string{"rustup", "target", "add", "x86_64-pc-windows-gnu"}).
		WithEnvVariable("CC", "x86_64-w64-mingw32-gcc").
		WithEnvVariable("CXX", "x86_64-w64-mingw32-g++").
		WithEnvVariable("AR", "x86_64-w64-mingw32-ar").
		WithEnvVariable("CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER", "x86_64-w64-mingw32-gcc")
}

func setupDarwinBuild(container *dagger.Container, platform Platform) *dagger.Container {
	// Note: Cross-compiling to macOS from Linux is complex and requires osxcross
	// This setup assumes building on a macOS host
	container = container.
		WithExec([]string{"rustup", "target", "add", getRustTarget(platform)})

	return container
}

func getRustTarget(p Platform) string {
	switch {
	case p.OS == "linux" && p.Arch == "amd64":
		return "x86_64-unknown-linux-gnu"
	case p.OS == "linux" && p.Arch == "arm64":
		return "aarch64-unknown-linux-gnu"
	case p.OS == "darwin" && p.Arch == "amd64":
		return "x86_64-apple-darwin"
	case p.OS == "darwin" && p.Arch == "arm64":
		return "aarch64-apple-darwin"
	case p.OS == "windows" && p.Arch == "amd64":
		return "x86_64-pc-windows-gnu"
	default:
		return "x86_64-unknown-linux-gnu"
	}
}

func getBinaryName(p Platform) string {
	if p.OS == "windows" {
		return "tailscale-server.exe"
	}
	return "tailscale-server"
}

func getExtension(p Platform) string {
	if p.OS == "windows" {
		return ".exe"
	}
	return ""
}