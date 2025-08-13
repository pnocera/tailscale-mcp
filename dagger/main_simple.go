package main

import (
	"context"
	"fmt"
	"log"
	"os"
	"path/filepath"

	"dagger.io/dagger"
)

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

	// Build for Linux x64 only (simplest case)
	fmt.Println("Building tailscale-server for Linux x64...")

	container := client.Container().
		From("rust:latest").
		WithMountedDirectory("/app", src).
		WithWorkdir("/app/tailscale-server").
		WithExec([]string{"apt-get", "update"}).
		WithExec([]string{"apt-get", "install", "-y", "pkg-config", "libssl-dev"}).
		WithExec([]string{"rustc", "--version"}).
		WithExec([]string{"cargo", "--version"}).
		WithExec([]string{"cat", "Cargo.toml"}).
		WithEnvVariable("CARGO_TARGET_DIR", "/app/target").
		WithEnvVariable("RUST_BACKTRACE", "full").
		WithExec([]string{
			"cargo", "build",
			"--release",
		})

	// Export the binary
	binary := container.File("/app/target/release/tailscale-server")
	
	// Create output directory
	outputDir := filepath.Join(projectRoot, "npm-package", "bin")
	if err := os.MkdirAll(outputDir, 0755); err != nil {
		log.Fatal(err)
	}

	// Export to host
	outputPath := filepath.Join(outputDir, "tailscale-server-linux-x64")
	exported, err := binary.Export(ctx, outputPath)
	if err != nil {
		log.Fatalf("Failed to export binary: %v", err)
	}

	// Make executable
	if err := os.Chmod(outputPath, 0755); err != nil {
		log.Printf("Failed to set executable permission: %v", err)
	}

	fmt.Printf("✅ Successfully built: %s (%v)\n", outputPath, exported)
}