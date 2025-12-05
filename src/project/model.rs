//! Project data models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::speaker::Speaker;

/// Root project configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    /// Project name.
    pub name: String,

    /// Project version.
    pub version: String,

    /// Template used to create this project.
    pub template: String,

    /// Speakers/characters in the project.
    pub speakers: Vec<Speaker>,

    /// Scenario configuration.
    pub scenario: Scenario,

    /// Project settings.
    pub settings: ProjectSettings,

    /// Project metadata.
    pub metadata: ProjectMetadata,
}

/// Scenario configuration for dialog generation.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Scenario {
    /// Scenario title.
    pub title: String,

    /// Setting description.
    pub setting: String,

    /// Mood/tone.
    pub mood: Mood,

    /// Goal of the dialog.
    pub goal: String,

    /// Main topic/idea.
    pub topic: String,

    /// Director's notes.
    pub notes: Vec<String>,

    /// Generation configuration.
    pub generation: GenerationConfig,
}

/// Mood/tone of the dialog.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mood {
    #[default]
    Casual,
    Professional,
    Excited,
    Serious,
    Humorous,
    Custom(String),
}

/// Generation configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GenerationConfig {
    /// Number of dialog exchanges.
    pub turns: u32,

    /// LLM model name.
    pub model: String,

    /// LLM temperature.
    pub temperature: f32,

    /// Apply LLM editing pass.
    pub edit_pass: bool,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            turns: 10,
            model: "llama3.2:latest".to_string(),
            temperature: 0.9,
            edit_pass: true,
        }
    }
}

/// Project settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectSettings {
    /// dialog-gen service URL.
    pub dialog_gen_url: String,

    /// `AllTalk` service URL.
    pub alltalk_url: String,

    /// Output audio format.
    pub output_format: AudioFormat,

    /// Audio sample rate in Hz.
    pub sample_rate: u32,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            dialog_gen_url: "http://localhost:8090".to_string(),
            alltalk_url: "http://localhost:7851".to_string(),
            output_format: AudioFormat::Wav,
            sample_rate: 24000,
        }
    }
}

/// Audio output format.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    #[default]
    Wav,
    Mp3,
}

/// Project metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectMetadata {
    /// When the project was created.
    pub created_at: DateTime<Utc>,

    /// When the project was last updated.
    pub updated_at: DateTime<Utc>,

    /// Number of times dialog has been generated.
    pub generation_count: u32,
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            created_at: now,
            updated_at: now,
            generation_count: 0,
        }
    }
}

impl Project {
    /// Create a new project with the given name and template.
    pub fn new(name: impl Into<String>, template: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: "1.0".to_string(),
            template: template.into(),
            speakers: Vec::new(),
            scenario: Scenario::default(),
            settings: ProjectSettings::default(),
            metadata: ProjectMetadata::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_new() {
        let project = Project::new("test-project", "two-person-podcast");
        assert_eq!(project.name, "test-project");
        assert_eq!(project.template, "two-person-podcast");
        assert_eq!(project.version, "1.0");
    }

    #[test]
    fn test_generation_config_defaults() {
        let config = GenerationConfig::default();
        assert_eq!(config.turns, 10);
        assert!((config.temperature - 0.9).abs() < f32::EPSILON);
        assert!(config.edit_pass);
    }

    #[test]
    fn test_project_settings_defaults() {
        let settings = ProjectSettings::default();
        assert_eq!(settings.dialog_gen_url, "http://localhost:8090");
        assert_eq!(settings.alltalk_url, "http://localhost:7851");
        assert_eq!(settings.sample_rate, 24000);
    }

    #[test]
    fn test_project_yaml_roundtrip() {
        let project = Project::new("test", "two-person-podcast");
        let yaml = serde_yaml::to_string(&project).expect("serialize");
        let loaded: Project = serde_yaml::from_str(&yaml).expect("deserialize");
        assert_eq!(project.name, loaded.name);
        assert_eq!(project.template, loaded.template);
    }

    #[test]
    fn test_mood_serialization() {
        let mood = Mood::Custom("mysterious".to_string());
        let json = serde_json::to_string(&mood).expect("serialize");
        let loaded: Mood = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(mood, loaded);
    }
}
