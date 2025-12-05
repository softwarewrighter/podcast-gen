//! podcast-gen CLI entry point.

use clap::Parser;
use podcast_gen::cli::{Cli, Commands};
use podcast_gen::error::Result;

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    // Set log level based on flags
    if cli.verbose {
        tracing::info!("Verbose mode enabled");
    }

    match cli.command {
        Commands::New {
            name,
            template,
            output,
            topic,
        } => {
            podcast_gen::cli::handlers::handle_new(
                &name,
                &template,
                output.as_deref(),
                topic.as_deref(),
            )?;
        }
        Commands::Generate {
            project,
            turns,
            no_edit,
        } => {
            podcast_gen::cli::handlers::handle_generate(&project, turns, no_edit)?;
        }
        Commands::Render {
            project,
            output,
            format,
            segment_only,
        } => {
            podcast_gen::cli::handlers::handle_render(
                &project,
                output.as_deref(),
                &format,
                segment_only,
            )?;
        }
        Commands::Run {
            project,
            output,
            regenerate,
        } => {
            podcast_gen::cli::handlers::handle_run(&project, output.as_deref(), regenerate)?;
        }
        Commands::Preview { project, segment } => {
            tracing::info!("Previewing project: {:?}, segment: {:?}", project, segment);
            // TODO: Implement preview
        }
        Commands::Templates => {
            podcast_gen::cli::handlers::handle_templates()?;
        }
        Commands::Voices { engine } => {
            podcast_gen::cli::handlers::handle_voices(engine.as_deref())?;
        }
    }

    Ok(())
}
