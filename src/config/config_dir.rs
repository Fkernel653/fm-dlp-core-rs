use crate::colors::error;
use std::{error::Error, path::PathBuf};

pub struct ConfigDir {
    pub dirname: String,
}

impl ConfigDir {
    pub fn new() -> Self {
        Self {
            dirname: String::from("fm-dlp"),
        }
    }

    pub fn home_dir() -> Result<PathBuf, Box<dyn Error>> {
        home::home_dir().ok_or_else(|| "Failed to find home directory".into())
    }

    pub fn config_dir(&self) -> PathBuf {
        match Self::home_dir() {
            Ok(home) => {
                use std::env;

                let dir = match env::consts::OS {
                    "windows" => {
                        let appdata = env::var("LOCALAPPDATA")
                            .or_else(|_| env::var("APPDATA"))
                            .unwrap_or_default();
                        PathBuf::from(appdata)
                    }
                    "macos" => home.join("Library").join("Application Support"),

                    _ => env::var_os("XDG_CONFIG_HOME")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| home.join(".config")),
                };

                dir
            }
            Err(e) => {
                eprintln!("{}", error(&format!("{e}")));
                PathBuf::new()
            }
        }
    }

    pub fn path(&self) -> PathBuf {
        self.config_dir().join(&self.dirname)
    }
}
