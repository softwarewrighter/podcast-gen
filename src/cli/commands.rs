//! CLI command definitions using clap.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Generate podcasts, audiobooks, and audio dramas from ideas using AI.
#[derive(Parser, Debug)]
#[command(name = "podgen")]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Configuration file path
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Suppress non-error output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Commands,
}

/// Available commands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new project from a template.
    New {
        /// Project name
        name: String,

        /// Template to use
        #[arg(short, long, default_value = "two-person-podcast")]
        template: String,

        /// Output directory
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Initial topic/idea for the podcast
        #[arg(long)]
        topic: Option<String>,
    },

    /// Generate dialog from project scenario.
    Generate {
        /// Project directory
        #[arg(short, long, default_value = ".")]
        project: PathBuf,

        /// Override number of dialog turns
        #[arg(long)]
        turns: Option<u32>,

        /// Skip LLM editing pass
        #[arg(long)]
        no_edit: bool,
    },

    /// Render dialog to audio.
    Render {
        /// Project directory
        #[arg(short, long, default_value = ".")]
        project: PathBuf,

        /// Output audio file
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Audio format (wav, mp3)
        #[arg(long, default_value = "wav")]
        format: String,

        /// Render segments only (don't stitch)
        #[arg(long)]
        segment_only: bool,
    },

    /// Run complete pipeline (generate + render).
    Run {
        /// Project directory
        #[arg(short, long, default_value = ".")]
        project: PathBuf,

        /// Output audio file
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Force regenerate dialog even if exists
        #[arg(long)]
        regenerate: bool,
    },

    /// Preview audio output.
    Preview {
        /// Project directory
        #[arg(short, long, default_value = ".")]
        project: PathBuf,

        /// Segment index to preview (all if not specified)
        #[arg(long)]
        segment: Option<usize>,
    },

    /// List available templates.
    Templates,

    /// List available TTS voices.
    Voices {
        /// Filter by TTS engine
        #[arg(long)]
        engine: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parse_new() {
        let cli = Cli::parse_from(["podgen", "new", "my-project"]);
        match cli.command {
            Commands::New { name, template, .. } => {
                assert_eq!(name, "my-project");
                assert_eq!(template, "two-person-podcast");
            }
            _ => panic!("Expected New command"),
        }
    }

    #[test]
    fn test_cli_parse_new_with_template() {
        let cli = Cli::parse_from(["podgen", "new", "my-project", "-t", "narration"]);
        match cli.command {
            Commands::New { name, template, .. } => {
                assert_eq!(name, "my-project");
                assert_eq!(template, "narration");
            }
            _ => panic!("Expected New command"),
        }
    }

    #[test]
    fn test_cli_parse_generate() {
        let cli = Cli::parse_from(["podgen", "generate", "-p", "/path/to/project"]);
        match cli.command {
            Commands::Generate {
                project, no_edit, ..
            } => {
                assert_eq!(project.to_str().unwrap(), "/path/to/project");
                assert!(!no_edit);
            }
            _ => panic!("Expected Generate command"),
        }
    }

    #[test]
    fn test_cli_parse_run() {
        let cli = Cli::parse_from(["podgen", "run", "--regenerate"]);
        match cli.command {
            Commands::Run { regenerate, .. } => {
                assert!(regenerate);
            }
            _ => panic!("Expected Run command"),
        }
    }

    #[test]
    fn test_cli_parse_templates() {
        let cli = Cli::parse_from(["podgen", "templates"]);
        assert!(matches!(cli.command, Commands::Templates));
    }

    #[test]
    fn test_cli_verbose_flag() {
        let cli = Cli::parse_from(["podgen", "-v", "templates"]);
        assert!(cli.verbose);
        assert!(!cli.quiet);
    }
}
