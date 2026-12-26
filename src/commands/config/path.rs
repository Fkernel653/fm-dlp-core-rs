//! Manages the `path` key in the configuration file.

use super::{config_dir::ConfigDir, error::ConfigError, manager::ConfigManager};
use std::path::PathBuf;

/// Manage the download path stored in the configuration file.
pub struct PathManager {
    pub manager: ConfigManager,
    pub path_key: &'static str,
}

impl PathManager {
    pub fn new(manager: ConfigManager) -> Self {
        Self {
            manager,
            path_key: "path",
        }
    }

    /// Validates and saves the download path to the configuration file.
    pub fn set_path(&self, path: String) -> Result<(), ConfigError> {
        let input_path = PathBuf::from(&path);

        if !input_path.is_dir() {
            return Err(ConfigError::NotADirectory(path));
        }

        let mut map = self.manager.load_config()?;
        map.insert(self.path_key.to_string(), toml::Value::String(path));
        self.manager.update_config(&map)?;

        Ok(())
    }

    /// Retrieves the download path from the configuration file.
    /// Falls back to the user's home directory on any error or missing key.
    pub fn get_path(&self) -> PathBuf {
        let home = ConfigDir::home_dir();

        let Ok(map) = self.manager.load_config() else {
            return home;
        };

        map.get(self.path_key)
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or(home)
    }
}
