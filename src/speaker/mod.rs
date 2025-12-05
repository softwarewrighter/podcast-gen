//! Speaker and voice configuration module.

mod model;
mod voice;

pub use model::{Gender, Personality, Speaker, SpeakerRole};
pub use voice::{TtsEngine, VoiceConfig, VoiceSettings};
