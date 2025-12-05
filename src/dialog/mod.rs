//! Dialog generation module.

mod client;
mod model;
mod parser;

pub use client::DialogGenClient;
pub use model::{Dialog, DialogMetadata, DialogSegment};
pub use parser::parse_dialog;
