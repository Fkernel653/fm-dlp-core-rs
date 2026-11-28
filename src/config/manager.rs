use std::{error::Error, fs, path::PathBuf};
use toml::{Value, map::Map};

pub struct ConfigManager {
    pub config_file: PathBuf,
}

impl ConfigManager {
    pub fn new(config_file: PathBuf) -> Self {
        Self { config_file }
    }
    pub fn update_config(&self, data: &Map<String, Value>) -> Result<String, Box<dyn Error>> {
        let toml_string = toml::to_string(&data)?;
        fs::write(&self.config_file, &toml_string)?;
        Ok(toml_string)
    }

    pub fn load_config(&self) -> Result<Map<String, Value>, Box<dyn Error>> {
        let config = &self.config_file;
        if !config.exists() {
            return Ok(Map::new());
        }
        let content = fs::read_to_string(config)?;
        Ok(toml::from_str(&content)?)
    }
}
