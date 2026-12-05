use crate::{
    colors::success,
    commands::download::params::DownloadParams,
    config::{config_dir::ConfigDir, manager::ConfigManager, parameters::ParametersManager},
};
use toml::{Value, map::Map};

/// Configuration container for download settings.
///
/// Handles loading, merging, and persisting download parameters via
/// `ParametersManager`, honoring the `use_saving` and `save` flags.
pub struct DownloadConfig<'a> {
    pub params: &'a DownloadParams,
    pub parameters_manager: ParametersManager,
}

impl<'a> DownloadConfig<'a> {
    /// Creates a new config container, resolving the default config file path.
    pub fn new(params: &'a DownloadParams) -> Self {
        let config_file = ConfigDir::new().full_path().join("config.toml");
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
    pub fn save_config(&self) {
        if self.params.save_config {
            self.parameters_manager.set_parameters(&self.params);
            if !self.params.quiet {
                println!("{}", success("Parameters has been successful saved"));
            }
        } else {
            return;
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
            let parameters = self.parameters_manager.get_parameters();
            if let Ok(Value::Table(table)) = Value::try_from(&parameters) {
                result.extend(table);
            }
        }

        if let Ok(Value::Table(current)) = Value::try_from(&self.params) {
            result.extend(current);
        }

        result
    }
}
