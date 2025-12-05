//! Dialog data models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Generated dialog with parsed segments.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Dialog {
    /// Unique identifier.
    pub id: String,

    /// When the dialog was generated.
    pub generated_at: DateTime<Utc>,

    /// Dialog segments (individual lines).
    pub segments: Vec<DialogSegment>,

    /// Generation metadata.
    pub metadata: DialogMetadata,
}

/// A single dialog segment (one speaker's line).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DialogSegment {
    /// Segment index.
    pub index: u32,

    /// Speaker identifier.
    pub speaker_id: String,

    /// The spoken text.
    pub text: String,

    /// Optional emotion hint.
    pub emotion: Option<String>,
}

/// Metadata about dialog generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DialogMetadata {
    /// LLM model used.
    pub model: String,

    /// Number of turns generated.
    pub turns: u32,

    /// Temperature used.
    pub temperature: f32,

    /// Input tokens consumed.
    pub prompt_tokens: u32,

    /// Output tokens generated.
    pub completion_tokens: u32,

    /// Generation time in milliseconds.
    pub generation_time_ms: u64,
}

impl Default for DialogMetadata {
    fn default() -> Self {
        Self {
            model: String::new(),
            turns: 0,
            temperature: 0.0,
            prompt_tokens: 0,
            completion_tokens: 0,
            generation_time_ms: 0,
        }
    }
}

impl Dialog {
    /// Create a new empty dialog.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            generated_at: Utc::now(),
            segments: Vec::new(),
            metadata: DialogMetadata::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_new() {
        let dialog = Dialog::new("dialog-001");
        assert_eq!(dialog.id, "dialog-001");
        assert!(dialog.segments.is_empty());
    }

    #[test]
    fn test_dialog_yaml_roundtrip() {
        let mut dialog = Dialog::new("test");
        dialog.segments.push(DialogSegment {
            index: 0,
            speaker_id: "host".to_string(),
            text: "Hello!".to_string(),
            emotion: Some("excited".to_string()),
        });

        let yaml = serde_yaml::to_string(&dialog).expect("serialize");
        let loaded: Dialog = serde_yaml::from_str(&yaml).expect("deserialize");
        assert_eq!(dialog.segments.len(), loaded.segments.len());
        assert_eq!(dialog.segments[0].text, loaded.segments[0].text);
    }
}
