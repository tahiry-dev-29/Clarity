use crate::tone::Tone;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use thiserror::Error;

pub const DEFAULT_ENDPOINT: &str = "https://api.groq.com/openai/v1/chat/completions";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub endpoint: String,
    pub model: String,
    #[serde(default = "default_tone")]
    pub tone: String,
    #[serde(default = "default_shortcut")]
    pub shortcut: String,
}

fn default_shortcut() -> String {
    "<Control><Alt>g".to_owned()
}

fn default_tone() -> String {
    "Editor".to_owned()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            endpoint: DEFAULT_ENDPOINT.to_owned(),
            model: String::new(),
            tone: default_tone(),
            shortcut: default_shortcut(),
        }
    }
}

impl Config {
    pub fn selected_tone(&self) -> Result<Tone, ConfigError> {
        Tone::ALL
            .into_iter()
            .find(|tone| tone.display_name() == self.tone)
            .ok_or(ConfigError::InvalidTone)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        let url = reqwest::Url::parse(&self.endpoint).map_err(|_| ConfigError::InvalidEndpoint)?;
        if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
            return Err(ConfigError::InvalidEndpoint);
        }
        if self.model.trim().is_empty() {
            return Err(ConfigError::MissingModel);
        }
        self.selected_tone()?;
        Ok(())
    }

    pub fn path() -> Result<PathBuf, ConfigError> {
        let dirs = directories::ProjectDirs::from("", "", "clarity")
            .ok_or(ConfigError::ConfigDirectoryUnavailable)?;
        Ok(dirs.config_dir().join("config.toml"))
    }

    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)?;
        Ok(toml::from_str(&text)?)
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        self.validate()?;
        let path = Self::path()?;
        let parent = path
            .parent()
            .ok_or(ConfigError::ConfigDirectoryUnavailable)?;
        fs::create_dir_all(parent)?;
        fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("API endpoint must be a valid HTTP or HTTPS URL")]
    InvalidEndpoint,
    #[error("Set an API model in preferences")]
    MissingModel,
    #[error("The saved tone is not supported")]
    InvalidTone,
    #[error("Could not determine the user's configuration directory")]
    ConfigDirectoryUnavailable,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    TomlDecode(#[from] toml::de::Error),
    #[error(transparent)]
    TomlEncode(#[from] toml::ser::Error),
}

#[cfg(test)]
mod tests {
    use super::{Config, DEFAULT_ENDPOINT};

    #[test]
    fn defaults_match_the_product_specification() {
        let config = Config::default();
        assert_eq!(config.endpoint, DEFAULT_ENDPOINT);
        assert_eq!(config.tone, "Editor");
        assert!(config.model.is_empty());
    }

    #[test]
    fn serialized_settings_never_include_a_secret_field() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        assert!(!serialized.contains("api_key"));
        assert!(!serialized.contains("secret"));
    }
}
