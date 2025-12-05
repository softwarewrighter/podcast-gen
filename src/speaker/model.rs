//! Speaker data models.

use serde::{Deserialize, Serialize};

use super::VoiceConfig;

/// A speaker/character in the podcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Speaker {
    /// Unique identifier.
    pub id: String,

    /// Display name.
    pub name: String,

    /// Role in the podcast.
    pub role: SpeakerRole,

    /// Personality traits for dialog generation.
    pub personality: Personality,

    /// Voice configuration for TTS.
    pub voice: VoiceConfig,
}

/// Speaker role in the podcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SpeakerRole {
    /// Main host.
    Host,
    /// Co-host.
    CoHost,
    /// Guest speaker.
    Guest,
    /// Narrator (for audiobooks/videos).
    Narrator,
    /// Generic character with description.
    Character {
        /// Character description.
        description: String,
    },
}

impl Default for SpeakerRole {
    fn default() -> Self {
        Self::Host
    }
}

/// Speaker personality for dialog generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Personality {
    /// Background/history.
    pub background: String,

    /// Personality traits.
    pub traits: Vec<String>,

    /// Speaking style description.
    pub speaking_style: String,

    /// Character motivations.
    pub motivations: String,
}

/// Speaker gender (for voice selection).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    #[default]
    Male,
    Female,
    Neutral,
}

impl Speaker {
    /// Create a new speaker with the given ID and name.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            role: SpeakerRole::default(),
            personality: Personality::default(),
            voice: VoiceConfig::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_speaker_new() {
        let speaker = Speaker::new("host1", "Maya");
        assert_eq!(speaker.id, "host1");
        assert_eq!(speaker.name, "Maya");
    }

    #[test]
    fn test_speaker_yaml_roundtrip() {
        let speaker = Speaker::new("host1", "Maya");
        let yaml = serde_yaml::to_string(&speaker).expect("serialize");
        let loaded: Speaker = serde_yaml::from_str(&yaml).expect("deserialize");
        assert_eq!(speaker.id, loaded.id);
        assert_eq!(speaker.name, loaded.name);
    }

    #[test]
    fn test_speaker_role_serialization() {
        let role = SpeakerRole::Character {
            description: "Mysterious stranger".to_string(),
        };
        let json = serde_json::to_string(&role).expect("serialize");
        let loaded: SpeakerRole = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(role, loaded);
    }
}
