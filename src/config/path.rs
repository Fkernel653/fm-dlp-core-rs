//! Manages the `path` key in the configuration file.

use std::path::PathBuf;

use crate::{
    colors::error,
    config::{config_dir::ConfigDir, manager::ConfigManager},
};

/// Manage the download path stored in the configuration file.
///
/// Provides methods to read and write the `path` key of the application's
/// TOML configuration. When no configuration file exists, the user's home
/// directory is used as a fallback.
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
    ///
    /// Returns `true` on success, panics if the path is not a directory or
    /// the config cannot be written.
    pub fn set_path(&self, path: String) -> bool {
        let input_path = PathBuf::from(&path);

        if !input_path.is_dir() {
            panic!("{}", error("Please enter the correct path!"));
        }

        let mut map = self.manager.load_config();
        map.insert(self.path_key.to_string(), toml::Value::String(path.clone()));

        self.manager.update_config(&map);
        true
    }

    /// Retrieves the download path from the configuration file.
    ///
    /// Falls back to the user's home directory if the config is missing,
    /// unreadable, or the stored path is absent.
    pub fn get_path(&self) -> PathBuf {
        let (home, map) = (ConfigDir::home_dir(), self.manager.load_config());
        let Some(path_value_option) = map.get(self.path_key) else {
            return home;
        };
        let Some(path_value) = path_value_option.as_str() else {
            return home;
        };
        PathBuf::from(path_value)
    }
}
