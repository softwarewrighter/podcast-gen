//! # Podcast-Gen
//!
//! Generate podcasts, audiobooks, and audio dramas from ideas using AI.
//!
//! This library provides the core functionality for the `podgen` CLI tool,
//! orchestrating dialog generation via `dialog-gen` and text-to-speech
//! synthesis via `alltalk-client-rs`.
//!
//! ## Architecture
//!
//! The library is organized into the following modules:
//!
//! - [`error`] - Error types and handling
//! - [`project`] - Project configuration and management
//! - [`template`] - Template system for common project types
//! - [`speaker`] - Speaker/voice configuration
//! - [`dialog`] - Dialog generation client and parsing
//! - [`audio`] - Audio rendering and assembly
//! - [`workflow`] - Pipeline orchestration
//! - [`config`] - Global configuration

pub mod audio;
pub mod cli;
pub mod config;
pub mod dialog;
pub mod error;
pub mod project;
pub mod speaker;
pub mod template;
pub mod workflow;

pub use error::{PodgenError, Result};
