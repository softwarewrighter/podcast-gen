//! Command handlers for CLI commands.

use crate::error::Result;

/// Handle the `new` command.
///
/// Creates a new project from a template.
pub fn handle_new(
    _name: &str,
    _template: &str,
    _output: Option<&std::path::Path>,
    _topic: Option<&str>,
) -> Result<()> {
    // TODO: Implement in Phase 2
    tracing::info!("Creating new project...");
    Ok(())
}

/// Handle the `generate` command.
///
/// Generates dialog for a project using the dialog-gen service.
pub fn handle_generate(
    _project: &std::path::Path,
    _turns: Option<u32>,
    _no_edit: bool,
) -> Result<()> {
    // TODO: Implement in Phase 3 (will become async when HTTP client is added)
    tracing::info!("Generating dialog...");
    Ok(())
}

/// Handle the `render` command.
///
/// Renders dialog to audio using the `AllTalk` service.
pub fn handle_render(
    _project: &std::path::Path,
    _output: Option<&std::path::Path>,
    _format: &str,
    _segment_only: bool,
) -> Result<()> {
    // TODO: Implement in Phase 4 (will become async when HTTP client is added)
    tracing::info!("Rendering audio...");
    Ok(())
}

/// Handle the `run` command.
///
/// Runs the complete pipeline (generate + render).
pub fn handle_run(
    _project: &std::path::Path,
    _output: Option<&std::path::Path>,
    _regenerate: bool,
) -> Result<()> {
    // TODO: Implement in Phase 5 (will become async when HTTP clients are added)
    tracing::info!("Running full pipeline...");
    Ok(())
}

/// Handle the `templates` command.
///
/// Lists available project templates.
pub fn handle_templates() -> Result<()> {
    // TODO: Implement in Phase 2
    println!("Available templates:");
    println!("  two-person-podcast  - Two hosts discussing a topic");
    println!("  three-person-podcast - Three hosts or two hosts with guest");
    println!("  narration           - Single narrator for video/audiobook");
    Ok(())
}

/// Handle the `voices` command.
///
/// Lists available TTS voices.
pub fn handle_voices(_engine: Option<&str>) -> Result<()> {
    // TODO: Implement in Phase 4 (will become async when HTTP client is added)
    tracing::info!("Listing available voices...");
    Ok(())
}
