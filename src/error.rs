//! Error types for podcast-gen.

use thiserror::Error;

/// Result type alias for podcast-gen operations.
pub type Result<T> = std::result::Result<T, PodgenError>;

/// Top-level error type for podcast-gen.
#[derive(Debug, Error)]
pub enum PodgenError {
    /// Project-related errors.
    #[error("Project error: {0}")]
    Project(#[from] ProjectError),

    /// Template-related errors.
    #[error("Template error: {0}")]
    Template(#[from] TemplateError),

    /// Dialog generation errors.
    #[error("Dialog generation error: {0}")]
    DialogGen(#[from] DialogGenError),

    /// Audio rendering errors.
    #[error("Audio error: {0}")]
    Audio(#[from] AudioError),

    /// Configuration errors.
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    /// I/O errors.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Project-related errors.
#[derive(Debug, Error)]
pub enum ProjectError {
    /// Project directory not found.
    #[error("Project not found: {0}")]
    NotFound(String),

    /// Invalid project structure.
    #[error("Invalid project structure: {0}")]
    InvalidStructure(String),

    /// Missing required file.
    #[error("Missing required file: {0}")]
    MissingFile(String),

    /// Serialization error.
    #[error("Serialization error: {0}")]
    Serialization(String),
}

/// Template-related errors.
#[derive(Debug, Error)]
pub enum TemplateError {
    /// Template not found.
    #[error("Template not found: {0}")]
    NotFound(String),

    /// Invalid template structure.
    #[error("Invalid template: {0}")]
    Invalid(String),

    /// Template expansion failed.
    #[error("Template expansion failed: {0}")]
    ExpansionFailed(String),
}

/// Dialog generation errors.
#[derive(Debug, Error)]
pub enum DialogGenError {
    /// Service unavailable.
    #[error("Dialog-gen service unavailable: {0}")]
    ServiceUnavailable(String),

    /// Generation failed.
    #[error("Dialog generation failed: {0}")]
    GenerationFailed(String),

    /// Invalid response from service.
    #[error("Invalid response from dialog-gen: {0}")]
    InvalidResponse(String),

    /// HTTP request failed.
    #[error("HTTP error: {0}")]
    Http(String),

    /// Parse error.
    #[error("Dialog parse error: {0}")]
    ParseError(String),
}

/// Audio rendering errors.
#[derive(Debug, Error)]
pub enum AudioError {
    /// TTS service unavailable.
    #[error("AllTalk service unavailable: {0}")]
    ServiceUnavailable(String),

    /// Rendering failed.
    #[error("Audio rendering failed: {0}")]
    RenderingFailed(String),

    /// Assembly failed.
    #[error("Audio assembly failed: {0}")]
    AssemblyFailed(String),

    /// Invalid audio data.
    #[error("Invalid audio data: {0}")]
    InvalidData(String),

    /// HTTP request failed.
    #[error("HTTP error: {0}")]
    Http(String),
}

/// Configuration errors.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Config file not found.
    #[error("Configuration file not found: {0}")]
    NotFound(String),

    /// Invalid configuration.
    #[error("Invalid configuration: {0}")]
    Invalid(String),

    /// Parse error.
    #[error("Configuration parse error: {0}")]
    ParseError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_project_not_found() {
        let err = PodgenError::Project(ProjectError::NotFound("test-project".into()));
        let display = err.to_string();
        assert!(display.contains("test-project"));
        assert!(display.contains("not found"));
    }

    #[test]
    fn test_error_display_dialog_gen_unavailable() {
        let err = PodgenError::DialogGen(DialogGenError::ServiceUnavailable(
            "connection refused".into(),
        ));
        let display = err.to_string();
        assert!(display.contains("connection refused"));
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let err: PodgenError = io_err.into();
        assert!(matches!(err, PodgenError::Io(_)));
    }
}
