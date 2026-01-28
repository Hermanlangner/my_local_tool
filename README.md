# Git Repository Browser

A cross-platform Git repository browser built with Rust and the GPUI framework.

## Features

- **Repository Management**: Browse and manage multiple Git repositories
- **Branch Viewing**: View local and remote branches with current branch highlighting
- **Commit History**: View commit history per branch with formatted timestamps
- **Modern UI**: Dark theme with a clean, VS Code-inspired interface
- **Cross-Platform**: Runs on macOS, Linux, and Windows (via GPUI)

## Prerequisites

- **Rust**: Version 1.93.0 or later (managed via [asdf](https://asdf-vm.com/) in this project)
- **Git**: System git installation for repository operations
- **GPUI Dependencies**: Platform-specific dependencies for GPUI

### Platform-Specific Dependencies

#### macOS
```bash
# GPUI requires Xcode Command Line Tools
xcode-select --install
```

#### Linux
```bash
# Ubuntu/Debian
sudo apt-get install libssl-dev pkg-config build-essential

# Fedora
sudo dnf install openssl-devel pkg-config gcc
```

## Installation

### Using asdf (Recommended)

This project uses asdf for Rust version management:

```bash
# Install asdf if you haven't already
# Follow instructions at https://asdf-vm.com/guide/getting-started.html

# Add Rust plugin
asdf plugin add rust

# Install the correct Rust version (defined in .tool-versions)
asdf install

# Verify installation
rustc --version  # Should show 1.93.0
```

### Manual Rust Installation

If not using asdf, install Rust via rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default 1.93.0
```

## Building

```bash
# Check that project compiles
cargo check

# Build debug version
cargo build

# Build optimized release version
cargo build --release
```

## Running the Application

```bash
# Run in development mode (with debug logging)
RUST_LOG=info cargo run

# Run the release build
./target/release/my_local_tool
```

### Configuration

The application stores its configuration at:
- **macOS**: `~/Library/Application Support/my_local_tool/config.toml`
- **Linux**: `~/.config/my_local_tool/config.toml`
- **Windows**: `%APPDATA%\my_local_tool\config.toml`

The configuration file is created automatically on first run with default settings:
```toml
window_size = [1200, 800]
manual_repositories = []
scanned_directories = []
```

## Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test suite
cargo test models::
cargo test git::repository
```

### Test Coverage

The project includes comprehensive unit tests for:
- Git operations (repository, branches, commits)
- Data models (repository, branch, commit models)
- Configuration management (settings persistence)

**Note**: Some scanner tests are currently failing as the directory scanning feature is not yet implemented in the UI.

## Development

### Code Quality

```bash
# Run linter
cargo clippy

# Format code
cargo fmt

# Check for unused dependencies
cargo machete
```

### Project Structure

```
src/
├── main.rs              # Application entry point
├── config/              # Configuration management
│   ├── mod.rs
│   └── settings.rs      # AppSettings with TOML persistence
├── git/                 # Git operations layer
│   ├── mod.rs
│   ├── repository.rs    # Git operations (branches, commits, checkout)
│   └── scanner.rs       # Directory scanning for repositories
├── models/              # Application state models
│   ├── mod.rs
│   ├── repo_model.rs    # Repository list management
│   ├── branch_model.rs  # Branch state and operations
│   └── commit_model.rs  # Commit history display
├── views/               # GPUI views
│   ├── mod.rs
│   ├── root_view.rs     # Main 3-panel layout
│   ├── sidebar.rs       # Repository list
│   ├── branch_list.rs   # Branch display
│   ├── commit_list.rs   # Commit history
│   └── search_bar.rs    # Search component (placeholder)
└── components/          # Reusable UI components
    ├── mod.rs
    ├── button.rs        # Button component
    └── list_item.rs     # List item component
```

## Known Limitations

1. **File Pickers Not Implemented**: Add/Scan buttons log actions but don't open file pickers yet
2. **Search Not Functional**: Search bar UI exists but isn't wired up to filter operations
3. **No Keyboard Shortcuts**: UI is currently mouse-only
4. **Blocking Git Operations**: Git operations run on the main thread (async implementation pending)
5. **Limited Error Recovery**: Errors are displayed but don't provide retry mechanisms

## Roadmap

- [ ] Implement file picker integration for Add/Scan buttons
- [ ] Add async git operations to prevent UI freezing
- [ ] Wire up search functionality
- [ ] Add keyboard navigation and shortcuts
- [ ] Implement scrolling for long lists
- [ ] Add diff viewing for commits
- [ ] Support for stashing and basic git operations
- [ ] Cross-platform testing on Linux and Windows

## Contributing

Contributions are welcome! Please ensure:
1. All tests pass: `cargo test`
2. Code is formatted: `cargo fmt`
3. No clippy warnings: `cargo clippy`
4. Add tests for new functionality

## License

This project is licensed under the MIT License.

## Acknowledgments

- Built with [GPUI](https://github.com/zed-industries/zed) - The GPU-accelerated UI framework from Zed
- Uses [git2](https://github.com/rust-lang/git2-rs) - Rust bindings to libgit2
