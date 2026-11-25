use std::path::PathBuf;

use crate::{
    colors::{error, set_colors, success},
    config::{config_dir::ConfigDir, manager::ConfigManager},
};

pub struct PathManager {
    pub config_manager: ConfigManager,
    pub path_key: String,
}

impl PathManager {
    pub fn new(config_manager: ConfigManager) -> Self {
        let path_key = String::from("path");

        Self {
            config_manager,
            path_key,
        }
    }
    pub fn set_path(&self, path: String) -> bool {
        let p = &self.config_manager.params;
        set_colors(p.color);
        let input_path = PathBuf::from(&path);

        if !input_path.is_dir() {
            panic!("{}", error("Please enter the correct path!"));
        }

        match self.config_manager.load_config() {
            Ok(mut map) => {
                map.insert(self.path_key.clone(), toml::Value::String(path.clone()));

                match self.config_manager.update_config(&map) {
                    Ok(_) => {
                        if !p.quiet {
                            println!("{}", success("Path saved successfully"));
                        }
                        true
                    }
                    Err(e) => {
                        eprintln!("{}", error(&format!("Failed to save config: {e}")));
                        false
                    }
                }
            }
            Err(e) => {
                eprintln!("{}", error(&format!("Failed to load config: {e}")));
                false
            }
        }
    }

    pub fn get_path(&self) -> PathBuf {
        let home = ConfigDir::home_dir().unwrap_or_else(|_| PathBuf::from("."));

        match self.config_manager.load_config() {
            Ok(map) => match map.get(&self.path_key) {
                Some(toml::Value::String(s)) => PathBuf::from(s),
                _ => home,
            },
            Err(_) => home,
        }
    }
}
