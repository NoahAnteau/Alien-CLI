#!/usr/bin/env bash

set -e

BINARY_NAME="alien"
SOURCE_BINARY="alien-macos"
INSTALL_DIR="$HOME/.local/bin"
TARGET="$INSTALL_DIR/$BINARY_NAME"

echo "Alien CLI Installer"
echo "----------------------"

# Check if binary exists
if [ ! -f "$SOURCE_BINARY" ]; then
  echo " Error: $SOURCE_BINARY not found in current directory."
  echo "Make sure you downloaded or built the binary first."
  exit 1
fi

# Create install directory if it doesn't exist
if [ ! -d "$INSTALL_DIR" ]; then
  echo "Creating $INSTALL_DIR..."
  mkdir -p "$INSTALL_DIR"
fi

# Copy binary
echo "Installing Alien CLI..."
cp "$SOURCE_BINARY" "$TARGET"

# Make executable
chmod +x "$TARGET"

echo "Installed to $TARGET"

# Detect shell config file
SHELL_NAME=$(basename "$SHELL")

if [ "$SHELL_NAME" = "zsh" ]; then
  SHELL_RC="$HOME/.zshrc"
elif [ "$SHELL_NAME" = "bash" ]; then
  SHELL_RC="$HOME/.bashrc"
else
  SHELL_RC="$HOME/.profile"
fi

# Add to PATH if not already there
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
  echo "Adding $INSTALL_DIR to PATH in $SHELL_RC..."
  echo "" >> "$SHELL_RC"
  echo "# Added by Alien CLI installer" >> "$SHELL_RC"
  echo "export PATH=\"$INSTALL_DIR:\$PATH\"" >> "$SHELL_RC"
  echo "PATH updated"
else
  echo "PATH already contains $INSTALL_DIR"
fi

echo ""
echo "Installation complete!"
echo ""
echo "Restart your terminal OR run:"
echo "source $SHELL_RC"
echo ""
echo "Then test with:"
echo "alien help"
echo ""
