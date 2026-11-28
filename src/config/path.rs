use std::path::PathBuf;

use crate::{
    colors::{error, success},
    config::{config_dir::ConfigDir, manager::ConfigManager},
};

pub struct PathManager {
    pub manager: ConfigManager,
    pub path_key: String,
    pub quiet: bool,
}

impl PathManager {
    pub fn new(manager: ConfigManager, quiet: bool) -> Self {
        Self {
            manager,
            path_key: String::from("path"),
            quiet,
        }
    }
    pub fn set_path(&self, path: String) -> bool {
        let input_path = PathBuf::from(&path);

        if !input_path.is_dir() {
            panic!("{}", error("Please enter the correct path!"));
        }

        match self.manager.load_config() {
            Ok(mut map) => {
                map.insert(self.path_key.clone(), toml::Value::String(path.clone()));

                match self.manager.update_config(&map) {
                    Ok(_) => {
                        if !self.quiet {
                            println!("{}", success("Path saved successfully"));
                        }
                        true
                    }
                    Err(e) => {
                        panic!("{}", error(&format!("Failed to save config: {e}")))
                    }
                }
            }
            Err(e) => {
                panic!("{}", error(&format!("Failed to load config: {e}")))
            }
        }
    }

    pub fn get_path(&self) -> PathBuf {
        let home = ConfigDir::home_dir().unwrap_or_else(|_| PathBuf::from("."));

        match self.manager.load_config() {
            Ok(map) => match map.get(&self.path_key) {
                Some(toml::Value::String(s)) => PathBuf::from(s),
                _ => home,
            },
            Err(_) => home,
        }
    }
}
