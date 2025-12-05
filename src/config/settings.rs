//! Global configuration settings.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{ConfigError, Result};
use crate::speaker::TtsEngine;

/// Global configuration loaded from config file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlobalConfig {
    /// dialog-gen service URL.
    pub dialog_gen_url: String,

    /// `AllTalk` service URL.
    pub alltalk_url: String,

    /// Default output format.
    pub output_format: String,

    /// Default sample rate.
    pub sample_rate: u32,

    /// Default LLM model.
    pub default_model: String,

    /// Default temperature.
    pub default_temperature: f32,

    /// Default number of turns.
    pub default_turns: u32,

    /// Default TTS engine.
    pub default_engine: TtsEngine,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            dialog_gen_url: "http://localhost:8090".to_string(),
            alltalk_url: "http://localhost:7851".to_string(),
            output_format: "wav".to_string(),
            sample_rate: 24000,
            default_model: "llama3.2:latest".to_string(),
            default_temperature: 0.9,
            default_turns: 10,
            default_engine: TtsEngine::Parler,
        }
    }
}

impl GlobalConfig {
    /// Load configuration from a TOML file.
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|_| ConfigError::NotFound(path.display().to_string()))?;

        toml::from_str(&content).map_err(|e| ConfigError::ParseError(e.to_string()).into())
    }

    /// Load from default location or return defaults.
    pub fn load_default() -> Self {
        if let Some(config_dir) = dirs::config_dir() {
            let config_path = config_dir.join("podgen").join("config.toml");
            if config_path.exists()
                && let Ok(config) = Self::load(&config_path)
            {
                return config;
            }
        }
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_global_config_defaults() {
        let config = GlobalConfig::default();
        assert_eq!(config.dialog_gen_url, "http://localhost:8090");
        assert_eq!(config.alltalk_url, "http://localhost:7851");
        assert_eq!(config.sample_rate, 24000);
    }

    #[test]
    fn test_global_config_load_default_returns_defaults() {
        // Should not panic even if no config file exists
        let config = GlobalConfig::load_default();
        assert_eq!(config.sample_rate, 24000);
    }

    #[test]
    fn test_global_config_toml_roundtrip() {
        let config = GlobalConfig::default();
        let toml_str = toml::to_string(&config).expect("serialize");
        let loaded: GlobalConfig = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(config, loaded);
    }
}
