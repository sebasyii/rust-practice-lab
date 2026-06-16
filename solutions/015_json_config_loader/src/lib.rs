use std::error::Error;
use std::fmt;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub app_name: String,
    pub port: u16,
    pub debug: bool,
}

#[derive(Debug)]
pub enum ConfigError {
    Json(serde_json::Error),
    EmptyName,
    InvalidPort,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "{error}"),
            Self::EmptyName => write!(formatter, "app_name must not be empty"),
            Self::InvalidPort => write!(formatter, "port must be greater than zero"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::EmptyName | Self::InvalidPort => None,
        }
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub fn load_config_str(input: &str) -> Result<AppConfig, ConfigError> {
    let config: AppConfig = serde_json::from_str(input)?;
    if config.app_name.trim().is_empty() {
        return Err(ConfigError::EmptyName);
    }
    if config.port == 0 {
        return Err(ConfigError::InvalidPort);
    }
    Ok(config)
}
