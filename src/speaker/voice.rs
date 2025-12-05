//! Voice configuration for TTS.

use serde::{Deserialize, Serialize};

use super::Gender;

/// Voice configuration for a speaker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VoiceConfig {
    /// TTS engine to use.
    pub engine: TtsEngine,

    /// Voice identifier (engine-specific).
    pub voice_id: String,

    /// Speaker gender.
    pub gender: Gender,

    /// Voice accent/style.
    pub accent: Option<String>,

    /// Natural language description (for Parler engine).
    pub description: Option<String>,

    /// Engine-specific settings.
    pub settings: VoiceSettings,
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            engine: TtsEngine::default(),
            voice_id: "Jon".to_string(),
            gender: Gender::default(),
            accent: None,
            description: None,
            settings: VoiceSettings::default(),
        }
    }
}

/// Supported TTS engines.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum TtsEngine {
    /// Parler TTS (description-based neural TTS).
    #[default]
    Parler,
    /// Piper TTS (fast ONNX-based).
    Piper,
    /// XTTS (voice cloning).
    Xtts,
}

/// Engine-specific voice settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VoiceSettings {
    /// Sampling temperature.
    pub temperature: f32,

    /// Speaking speed multiplier.
    pub speed: f32,

    /// Pause after segment in milliseconds.
    pub pause_after_ms: u32,
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            temperature: 0.7,
            speed: 1.0,
            pause_after_ms: 500,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voice_config_defaults() {
        let config = VoiceConfig::default();
        assert_eq!(config.engine, TtsEngine::Parler);
        assert_eq!(config.voice_id, "Jon");
    }

    #[test]
    fn test_voice_settings_defaults() {
        let settings = VoiceSettings::default();
        assert!((settings.temperature - 0.7).abs() < f32::EPSILON);
        assert!((settings.speed - 1.0).abs() < f32::EPSILON);
        assert_eq!(settings.pause_after_ms, 500);
    }

    #[test]
    fn test_tts_engine_serialization() {
        let engine = TtsEngine::Xtts;
        let json = serde_json::to_string(&engine).expect("serialize");
        assert_eq!(json, "\"xtts\"");
    }
}
