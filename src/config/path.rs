//! Manages the `path` key in the configuration file.

use std::path::PathBuf;

use crate::{
    colors::{error, success},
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
    pub quiet: bool,
}

impl PathManager {
    pub fn new(manager: ConfigManager, quiet: bool) -> Self {
        Self {
            manager,
            path_key: "path",
            quiet,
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

        match self.manager.load_config() {
            Ok(mut map) => {
                map.insert(self.path_key.to_string(), toml::Value::String(path.clone()));

                match self.manager.update_config(&map) {
                    Ok(_) => {
                        if !self.quiet {
                            println!("{}", success("Path saved successfully"));
                        }
                        true
                    }
                    Err(e) => {
                        panic!("{}", error(&format!("Failed to save config: {e}")))
                    }
                }
            }
            Err(e) => {
                panic!("{}", error(&format!("Failed to load config: {e}")))
            }
        }
    }

    /// Retrieves the download path from the configuration file.
    ///
    /// Falls back to the user's home directory if the config is missing,
    /// unreadable, or the stored path is absent.
    pub fn get_path(&self) -> PathBuf {
        let home = ConfigDir::home_dir().unwrap_or_else(|_| PathBuf::from("."));

        match self.manager.load_config() {
            Ok(map) => match map.get(self.path_key) {
                Some(toml::Value::String(s)) => PathBuf::from(s),
                _ => home,
            },
            Err(_) => home,
        }
    }
}
