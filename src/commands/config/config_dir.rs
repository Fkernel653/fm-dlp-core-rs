//! Platform-specific configuration directory resolution.

use std::path::PathBuf;

/// Resolves the application's configuration directory per OS conventions.
pub struct ConfigDir {
    pub dirname: &'static str,
}

impl ConfigDir {
    pub fn new() -> Self {
        Self { dirname: "fm-dlp" }
    }

    /// Returns the user's home directory.
    pub fn home_dir() -> PathBuf {
        sysdirs::home_dir().unwrap_or(PathBuf::from("."))
    }

    /// Returns the basic configuration folder or panic in the absence of this folder for the current OS.
    ///
    /// |Platform | Value                                 | Example                                    |
    /// | ------- | ------------------------------------- | ------------------------------------------ |
    /// | Linux   | `$XDG_CONFIG_HOME` or `$HOME`/.config | /home/user/.config                        |
    /// | macOS   | `$HOME`/Library/Application Support   | /Users/User/Library/Application Support   |
    /// | Windows | `{FOLDERID_RoamingAppData}`           | C:\Users\User\AppData\Roaming             |
    /// | iOS     | sandbox/Library/Application Support   | &lt;sandbox&gt;/Library/Application Support |
    /// | Android | files directory (after init)          | /data/data/com.example/files               |
    /// | WASM    | `None`                                |                                            |
    ///
    /// Docstring is based by sysdirs::config_dir()
    pub fn config_dir(&self) -> Option<PathBuf> {
        sysdirs::config_dir()
    }

    /// Returns the full path to the application's config directory.
    pub fn full_path(&self) -> Option<PathBuf> {
        let dir = self.config_dir()?;
        Some(dir.join(self.dirname))
    }
}
