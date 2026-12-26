use super::params::DownloadParams;
use crate::{
    colors::success,
    commands::config::{
        config_dir::ConfigDir, error::ConfigError, manager::ConfigManager,
        parameters::ParametersManager,
    },
};
use toml::{Value, map::Map};

/// Configuration container for download settings.
pub struct DownloadConfig<'a> {
    pub params: &'a DownloadParams,
    pub parameters_manager: ParametersManager,
}

impl<'a> DownloadConfig<'a> {
    /// Creates a new config container.
    ///
    /// Returns `Result<_, ConfigError>` so it composes with `?` in callers
    /// that already return `Result<_, ConfigError>` (e.g. `Download::new`).
    pub fn new(params: &'a DownloadParams) -> Result<Self, ConfigError> {
        let config_file = ConfigDir::new()
            .full_path()
            .ok_or(ConfigError::NoConfigDir)?
            .join("config.toml");

        // `ConfigManager::new` creates the file but not its parent directory.
        // Ensure the directory exists first, otherwise `File::create` fails
        // with `NotFound` on a fresh install.
        if let Some(parent) = config_file.parent() {
            std::fs::create_dir_all(parent).map_err(|source| ConfigError::CreateFile {
                path: parent.display().to_string(),
                source,
            })?;
        }

        let parameters_manager = ParametersManager::new(ConfigManager::new(config_file)?);

        Ok(Self {
            params,
            parameters_manager,
        })
    }

    /// Saves current download settings if `save_config` is true.
    pub fn save_config(&self) -> Result<(), ConfigError> {
        if self.params.save_config {
            self.parameters_manager.set_parameters(self.params)?;
            if !self.params.quiet {
                println!("{}", success("Parameters have been successfully saved"));
            }
        }
        Ok(())
    }

    /// Applies saved configuration and merges with current params.
    pub fn apply_config(&self) -> Result<Map<String, Value>, ConfigError> {
        let mut result = Map::new();

        if self.params.use_saving {
            let parameters = self.parameters_manager.get_parameters()?;
            if let Value::Table(table) = parameters {
                result.extend(table);
            }
        }

        // Propagate conversion errors instead of silently swallowing them.
        let current =
            Value::try_from(self.params).map_err(|source| ConfigError::SerializeToml { source })?;
        if let Value::Table(current) = current {
            result.extend(current);
        }

        Ok(result)
    }
}
