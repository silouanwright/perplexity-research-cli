# prx - Perplexity Research CLI

Lightning-fast way to open Perplexity AI Research mode from your terminal.

## Installation

### Homebrew (Recommended)

```bash
brew tap silouanwright/perplexity-research-cli
brew install prx
```

### From Source

```bash
git clone https://github.com/silouanwright/perplexity-research-cli.git
cd perplexity-research-cli
cargo build --release

# System-wide installation (requires sudo)
sudo cp target/release/prx /usr/local/bin/

# OR User-local installation (recommended)
mkdir -p ~/.local/bin
cp target/release/prx ~/.local/bin/
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc
```

### Direct Download

```bash
curl -L https://github.com/silouanwright/perplexity-research-cli/releases/latest/download/prx-macos.tar.gz | tar xz
chmod +x prx
mv prx ~/.local/bin/  # Or /usr/local/bin/ with sudo
```

## Usage

### Basic Usage

```bash
prx "how does rust memory management work"
```

### Configuration

Create a config file to set your default preferences:

```bash
# Initialize config with defaults
prx --init-config
```

This creates `~/.config/prx/config.toml`:
```toml
browser = "edge"  # Options: edge, chrome, safari
refocus = true    # Return focus to terminal after opening
```

### Options

```bash
# Use Chrome instead of default browser
prx --browser chrome "your query"

# Don't refocus original app
prx --no-refocus "your query"

# Install Chrome extension
prx --install-extension

# Initialize configuration file
prx --init-config
```

## Chrome Extension

The Chrome extension automatically selects Research mode and submits your query. To install:

1. Run `prx --install-extension`
2. Open Chrome/Edge and navigate to `chrome://extensions/`
3. Enable Developer Mode
4. Click "Load unpacked"
5. Select `~/.config/prx/chrome-extension`

## Requirements

- macOS
- Microsoft Edge, Google Chrome, or Safari
- Terminal with accessibility permissions

## Permissions

On first run, macOS will ask for accessibility permissions for Terminal/iTerm2. This is required for the app switching functionality.

## Building from Source

```bash
cargo build --release
```

## License

MIT