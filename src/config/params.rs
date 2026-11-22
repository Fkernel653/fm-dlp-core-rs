use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::config_dir::ConfigDir;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfigParams {
    pub quiet: bool,
    pub color: bool,
    pub config_file: PathBuf,
}

impl ConfigParams {
    pub fn new(quiet: bool, color: bool) -> Self {
        let config_file = PathBuf::from(ConfigDir::new(color).path().join("config.toml"));

        Self {
            quiet,
            color,
            config_file,
        }
    }
}
