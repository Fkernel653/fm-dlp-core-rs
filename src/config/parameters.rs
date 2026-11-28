use std::error::Error;
use toml::{Value, map::Map};

use crate::{
    colors::success, commands::download::params::DownloadParams, config::manager::ConfigManager,
};

pub struct ParametersManager {
    pub manager: ConfigManager,
    pub param_key: String,
}

impl ParametersManager {
    pub fn new(manager: ConfigManager) -> Self {
        Self {
            manager,
            param_key: "parameters".to_string(),
        }
    }

    pub fn set_parameters(&self, params: &DownloadParams) -> Result<String, Box<dyn Error>> {
        let mut config = self.manager.load_config()?;
        let value = Value::try_from(params)?;
        config.insert(self.param_key.clone(), value);

        self.manager.update_config(&config)?;

        Ok(success("Parameters have been successfully saved"))
    }

    pub fn get_parameters(&self) -> Result<DownloadParams, Box<dyn Error>> {
        let config = self.manager.load_config()?;

        let value = config
            .get(&self.param_key)
            .cloned()
            .unwrap_or_else(|| Value::Table(Map::new()));

        Ok(value.try_into()?)
    }
}
