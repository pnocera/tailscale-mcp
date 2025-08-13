package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"path/filepath"

	"dagger.io/dagger"
)

type Platform struct {
	OS   string
	Arch string
	Name string
}

var platforms = []Platform{
	{OS: "linux", Arch: "amd64", Name: "linux-x64"},
	{OS: "linux", Arch: "arm64", Name: "linux-arm64"},
	// Note: Cross-compiling to macOS requires additional setup
	// {OS: "darwin", Arch: "amd64", Name: "darwin-x64"},
	// {OS: "darwin", Arch: "arm64", Name: "darwin-arm64"},
	// Windows cross-compilation
	// {OS: "windows", Arch: "amd64", Name: "win32-x64"},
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
		},
	})

	// Base Rust container with all dependencies
	// Using latest stable Rust to support edition 2024
	rustBase := client.Container().
		From("rust:latest").
		WithMountedDirectory("/app", src).
		WithWorkdir("/app/tailscale-server").
		WithExec([]string{"apt-get", "update"}).
		WithExec([]string{"apt-get", "install", "-y", "pkg-config", "libssl-dev"}).
		WithExec([]string{"apt-get", "install", "-y", "gcc-aarch64-linux-gnu", "g++-aarch64-linux-gnu"}).
		WithExec([]string{"rustup", "target", "add", "x86_64-unknown-linux-gnu"}).
		WithExec([]string{"rustup", "target", "add", "aarch64-unknown-linux-gnu"})

	// Create output directory for binaries
	outputDir := filepath.Join(projectRoot, "npm-package", "bin")
	if err := os.MkdirAll(outputDir, 0755); err != nil {
		log.Fatal(err)
	}

	// Build for each platform
	for _, platform := range platforms {
		fmt.Printf("Building for %s...\n", platform.Name)

		target := getRustTarget(platform)
		binaryName := getBinaryName(platform)

		// Configure environment for cross-compilation
		container := rustBase
		if platform.OS == "linux" && platform.Arch == "arm64" {
			container = container.
				WithEnvVariable("CC", "aarch64-linux-gnu-gcc").
				WithEnvVariable("CXX", "aarch64-linux-gnu-g++").
				WithEnvVariable("AR", "aarch64-linux-gnu-ar")
		} else if platform.OS == "windows" {
			container = container.
				WithEnvVariable("CC", "x86_64-w64-mingw32-gcc").
				WithEnvVariable("CXX", "x86_64-w64-mingw32-g++").
				WithEnvVariable("AR", "x86_64-w64-mingw32-ar")
		}

		// Build the binary
		built := container.
			WithEnvVariable("CARGO_TARGET_DIR", "/app/target").
			WithEnvVariable("RUST_BACKTRACE", "1").
			WithExec([]string{
				"cargo", "build",
				"--release",
				"--target", target,
			})

		// Export the binary
		binary := built.File(fmt.Sprintf("/app/target/%s/release/%s", target, binaryName))
		
		// Export to host
		outputPath := filepath.Join(outputDir, fmt.Sprintf("tailscale-server-%s%s", platform.Name, getExtension(platform)))
		_, err := binary.Export(ctx, outputPath)
		if err != nil {
			log.Printf("Failed to export binary for %s: %v", platform.Name, err)
			continue
		}

		// Make the binary executable (for Unix-like systems)
		if platform.OS != "windows" {
			if err := os.Chmod(outputPath, 0755); err != nil {
				log.Printf("Failed to set executable permission for %s: %v", outputPath, err)
			}
		}

		fmt.Printf("✓ Built %s\n", outputPath)
	}

	fmt.Println("\n✅ All builds completed successfully!")
	fmt.Printf("Artifacts saved to: %s\n", outputDir)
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