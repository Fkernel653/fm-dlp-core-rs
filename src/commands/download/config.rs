use crate::{
    colors::error,
    commands::download::params::DownloadParams,
    config::{config_dir::ConfigDir, manager::ConfigManager, parameters::ParametersManager},
};
use toml::{Value, map::Map};

/// Configuration container for download settings.
///
/// Handles loading, merging, and persisting download parameters via
/// `ParametersManager`, honoring the `use_saving` and `save` flags.
pub struct DownloadConfig {
    pub params: DownloadParams,
    pub parameters_manager: ParametersManager,
}

impl DownloadConfig {
    /// Creates a new config container, resolving the default config file path.
    pub fn new(params: DownloadParams) -> Self {
        let config_file = ConfigDir::new().path().join("config.toml");
        let parameters_manager = ParametersManager::new(ConfigManager::new(config_file));

        Self {
            params,
            parameters_manager,
        }
    }

    /// Saves current download settings to the persistent config file.
    ///
    /// Only executed if `params.save` is true. Returns true on success or
    /// when no save was needed, panics on error.
    pub fn save_config(&self) -> bool {
        if self.params.save {
            match self.parameters_manager.set_parameters(&self.params) {
                Ok(r) => {
                    println!("{r}");
                    true
                }
                Err(e) => {
                    panic!("{}", error(&format!("Failed to save config: {e}")))
                }
            }
        } else {
            false
        }
    }

    /// Applies saved configuration settings if requested and returns merged params.
    ///
    /// If `use_saving` is true, previously saved parameters are merged with
    /// current instance values, giving priority to current values. Otherwise,
    /// current values are returned unchanged.
    pub fn apply_config(&self) -> Map<String, Value> {
        let mut result = Map::new();

        if self.params.use_saving {
            match self.parameters_manager.get_parameters() {
                Ok(saved) => {
                    if let Ok(Value::Table(table)) = Value::try_from(&saved) {
                        result.extend(table);
                    }
                }
                Err(e) => {
                    panic!("{}", error(&format!("Failed to load config: {e}")));
                }
            }
        }

        if let Ok(Value::Table(current)) = Value::try_from(&self.params) {
            result.extend(current);
        }

        result
    }
}
