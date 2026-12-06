//! Reads and writes the `[parameters]` section of the config file.

use super::{error::ConfigError, manager::ConfigManager};
use crate::commands::download::params::DownloadParams;
use toml::{Value, map::Map};

/// Manage download parameters stored in the configuration file.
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
    pub fn set_parameters(&self, params: &DownloadParams) -> Result<(), ConfigError> {
        let mut config = self.manager.load_config()?;

        let value =
            Value::try_from(params).map_err(|e| ConfigError::ParamsConversion(e.to_string()))?;

        config.insert(self.param_key.to_string(), value);
        self.manager.update_config(&config)?;

        Ok(())
    }

    /// Retrieves download parameters from the configuration file.
    pub fn get_parameters(&self) -> Result<Value, ConfigError> {
        let config = self.manager.load_config()?;

        let value = config
            .get(self.param_key)
            .cloned()
            .unwrap_or_else(|| Value::Table(Map::new()));

        Ok(value)
    }
}
