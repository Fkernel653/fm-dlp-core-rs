//! Configuration management for fm-dlp using persistent TOML storage.
//!
//! Handles reading, writing, and managing application configuration including
//! download paths and download parameters. Configuration is stored in a
//! platform-specific user config directory:
//!
//! - Windows: `%LOCALAPPDATA%\fm-dlp\config.toml`
//! - macOS: `~/Library/Application Support/fm-dlp/config.toml`
//! - Linux: `$XDG_CONFIG_HOME/fm-dlp/config.toml` or `~/.config/fm-dlp/config.toml`
//!
//! Submodules:
//! - `config_dir`: platform-specific config directory resolution.
//! - `manager`: low-level TOML file I/O (`ConfigManager`).
//! - `parameters`: reads/writes the `[parameters]` section.
//! - `path`: reads/writes the `path` key.

pub mod config_dir;
pub mod error;
pub mod manager;
pub mod parameters;
pub mod path;
