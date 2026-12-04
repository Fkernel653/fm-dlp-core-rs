//! Low-level TOML configuration file manager.

use std::{fs, path::PathBuf};
use toml::{Value, map::Map};

use crate::colors::error;

/// Manage application configuration stored in a TOML file.
pub struct ConfigManager {
    pub config_file: PathBuf,
}

impl ConfigManager {
    pub fn new(config_file: PathBuf) -> Self {
        let c = config_file.display();

        if !config_file.exists() {
            match fs::File::create(&config_file) {
                Ok(_) => Self { config_file },
                Err(e) => {
                    let e_msg = "Failed to create config file";
                    panic!("{}", error(&format!("{e_msg} '{c}': {e}")))
                }
            }
        } else {
            if !config_file.is_file() || config_file.is_empty() {
                panic!("{}", error("Failed to find config file '{c}'"))
            }
            Self { config_file }
        }
    }

    /// Writes `data` to the config file as TOML.
    ///
    /// Returns the serialized TOML string on success.
    pub fn update_config(&self, data: &Map<String, Value>) -> String {
        match toml::to_string(data) {
            Ok(toml_string) => match fs::write(&self.config_file, &toml_string) {
                Ok(_) => toml_string,
                Err(e) => {
                    let c = self.config_file.display();
                    let e_msg = "Failed to write data to config_file";

                    panic!("{}", error(&format!("{e_msg} '{c}': {e}")));
                }
            },
            Err(e) => panic!(
                "{}",
                error(&format!("Failed to serialize data to string: {e}"))
            ),
        }
    }

    /// Loads and parses the TOML config.
    ///
    /// Returns with configuration map.
    pub fn load_config(&self) -> Map<String, Value> {
        let conf = &self.config_file;
        let c = conf.display();
        let e_msg = "Failed to load config";

        match fs::read_to_string(conf) {
            Ok(content) => match toml::from_str(&content) {
                Ok(map) => map,
                Err(e) => panic!("{}", error(&format!("{e_msg} '{c}': {e}"))),
            },
            Err(e) => panic!("{}", error(&format!("{e_msg} '{c}': {e}"))),
        }
    }
}
