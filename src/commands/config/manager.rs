//! Low-level TOML configuration file manager.

use super::error::ConfigError;
use std::{fs, path::PathBuf};
use toml::{Value, map::Map};

/// Manage application configuration stored in a TOML file.
pub struct ConfigManager {
    pub config_file: PathBuf,
}

impl ConfigManager {
    pub fn new(config_file: PathBuf) -> Result<Self, ConfigError> {
        let path_str = config_file.display().to_string();

        if !config_file.exists() {
            fs::File::create(&config_file).map_err(|source| ConfigError::CreateFile {
                path: path_str,
                source,
            })?;
            return Ok(Self { config_file });
        }

        if !config_file.is_file() {
            return Err(ConfigError::NotAFile { path: path_str });
        }

        Ok(Self { config_file })
    }

    /// Writes `data` to the config file as TOML.
    pub fn update_config(&self, data: &Map<String, Value>) -> Result<String, ConfigError> {
        let toml_string =
            toml::to_string(data).map_err(|source| ConfigError::SerializeToml { source })?;

        fs::write(&self.config_file, &toml_string).map_err(|source| ConfigError::WriteFile {
            path: self.config_file.display().to_string(),
            source,
        })?;

        Ok(toml_string)
    }

    /// Loads and parses the TOML config.
    pub fn load_config(&self) -> Result<Map<String, Value>, ConfigError> {
        let path_str = self.config_file.display().to_string();

        let content =
            fs::read_to_string(&self.config_file).map_err(|source| ConfigError::ReadFile {
                path: path_str.clone(),
                source,
            })?;

        toml::from_str(&content).map_err(|source| ConfigError::ParseToml {
            path: path_str,
            source,
        })
    }
}
