//! Reads and writes the `[parameters]` section of the config file.

use toml::{Value, map::Map};

use crate::{
    colors::error, commands::download::params::DownloadParams, config::manager::ConfigManager,
};

/// Manage download parameters stored in the configuration file.
///
/// Provides methods to read and write the `[parameters]` section of the
/// application's TOML configuration: codec, bitrate, quality, job count,
/// boolean flags, and optional cookies/remote values.
pub struct ParametersManager {
    pub manager: ConfigManager,
    pub param_key: &'static str,
}

impl ParametersManager {
    pub fn new(manager: ConfigManager) -> Self {
        Self {
            manager,
            param_key: "parameters",
        }
    }

    /// Writes download parameters to the configuration file.
    ///
    /// Returns a true, or an panic if writing fails.
    pub fn set_parameters(&self, params: &DownloadParams) -> bool {
        let mut config = self.manager.load_config();
        match Value::try_from(params) {
            Ok(value) => {
                config.insert(self.param_key.to_string(), value);
                self.manager.update_config(&config);

                true
            }
            Err(e) => panic!(
                "{}",
                error(&format!("Failed to converting download params: {e}"))
            ),
        }
    }

    /// Retrieves download parameters from the configuration file.
    ///
    /// Returns an empty `DownloadParams` if the file does not exist or the
    /// `[parameters]` section is missing.
    pub fn get_parameters(&self) -> Value {
        let config = self.manager.load_config();

        let value = config
            .get(self.param_key)
            .cloned()
            .unwrap_or_else(|| Value::Table(Map::new()));

        value
    }
}
