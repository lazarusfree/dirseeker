#!/bin/bash

# DirSeeker Installation Script
# Made with love by n0vember

echo "🔧 Installing DirSeeker..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found. Please install Rust first:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Build the project
echo "📦 Building DirSeeker..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi

# Create symlink to make it globally accessible
echo "🔗 Creating global symlink..."
sudo ln -sf "$(pwd)/target/release/dirseeker" /usr/local/bin/dirseeker

if [ $? -eq 0 ]; then
    echo "✅ DirSeeker installed successfully!"
    echo "🎯 You can now use 'dirseeker' from anywhere"
    echo ""
    echo "📖 Example usage:"
    echo "   dirseeker --url http://example.com --wordlist wordlist.txt"
    echo "   dirseeker --help"
else
    echo "❌ Installation failed. You may need sudo privileges."
    echo "💡 Alternative: Add the binary to your PATH manually:"
    echo "   export PATH=\"$(pwd)/target/release:\$PATH\""
fi
