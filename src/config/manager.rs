//! Low-level TOML configuration file manager.

use std::{error::Error, fs, path::PathBuf};
use toml::{Value, map::Map};

/// Manage application configuration stored in a TOML file.
pub struct ConfigManager {
    pub config_file: PathBuf,
}

impl ConfigManager {
    pub fn new(config_file: PathBuf) -> Self {
        Self { config_file }
    }

    /// Writes `data` to the config file as TOML.
    ///
    /// Returns the serialized TOML string on success.
    pub fn update_config(&self, data: &Map<String, Value>) -> Result<String, Box<dyn Error>> {
        let toml_string = toml::to_string(data)?;
        fs::write(&self.config_file, &toml_string)?;
        Ok(toml_string)
    }

    /// Loads and parses the TOML config.
    ///
    /// Returns an empty map if the file does not exist.
    pub fn load_config(&self) -> Result<Map<String, Value>, Box<dyn Error>> {
        let c = &self.config_file;
        if !c.exists() {
            return Ok(Map::new());
        }
        let content = fs::read_to_string(c)?;
        Ok(toml::from_str(&content)?)
    }
}
