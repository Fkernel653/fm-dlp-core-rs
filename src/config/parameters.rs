//! Reads and writes the `[parameters]` section of the config file.

use std::error::Error;
use toml::{Value, map::Map};

use crate::{
    colors::success, commands::download::params::DownloadParams, config::manager::ConfigManager,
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
    /// Returns a success message on success, or an error if writing fails.
    pub fn set_parameters(&self, params: &DownloadParams) -> Result<String, Box<dyn Error>> {
        let mut config = self.manager.load_config()?;
        let value = Value::try_from(params)?;
        config.insert(self.param_key.to_string(), value);

        self.manager.update_config(&config)?;

        Ok(success("Parameters have been successfully saved"))
    }

    /// Retrieves download parameters from the configuration file.
    ///
    /// Returns an empty `DownloadParams` if the file does not exist or the
    /// `[parameters]` section is missing.
    pub fn get_parameters(&self) -> Result<DownloadParams, Box<dyn Error>> {
        let config = self.manager.load_config()?;

        let value = config
            .get(self.param_key)
            .cloned()
            .unwrap_or_else(|| Value::Table(Map::new()));

        Ok(value.try_into()?)
    }
}
