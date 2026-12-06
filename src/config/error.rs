use std::fmt;

#[derive(Debug)]
pub enum ConfigError {
    NoConfigDir,
    CreateFile {
        path: String,
        source: std::io::Error,
    },
    NotAFile {
        path: String,
    },
    WriteFile {
        path: String,
        source: std::io::Error,
    },
    ReadFile {
        path: String,
        source: std::io::Error,
    },
    ParseToml {
        path: String,
        source: toml::de::Error,
    },
    SerializeToml {
        source: toml::ser::Error,
    },
    ParamsConversion(String),
    NotADirectory(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigDir => write!(f, "Failed to find config directory"),
            Self::CreateFile { path, source } => {
                write!(f, "Failed to create config file '{path}': {source}")
            }
            Self::NotAFile { path } => {
                write!(f, "Config path exists but is not a file: '{path}'")
            }
            Self::WriteFile { path, source } => {
                write!(f, "Failed to write config file '{path}': {source}")
            }
            Self::ReadFile { path, source } => {
                write!(f, "Failed to read config file '{path}': {source}")
            }
            Self::ParseToml { path, source } => {
                write!(f, "Failed to parse config file '{path}': {source}")
            }
            Self::SerializeToml { source } => {
                write!(f, "Failed to serialize config: {source}")
            }
            Self::ParamsConversion(msg) => {
                write!(f, "Failed to convert download params: {msg}")
            }
            Self::NotADirectory(path) => {
                write!(f, "Path is not a directory: '{path}'")
            }
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CreateFile { source, .. } => Some(source),
            Self::WriteFile { source, .. } => Some(source),
            Self::ReadFile { source, .. } => Some(source),
            Self::ParseToml { source, .. } => Some(source),
            Self::SerializeToml { source } => Some(source),
            _ => None,
        }
    }
}
