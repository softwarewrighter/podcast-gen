//! Project loading from disk.

use std::path::Path;

use crate::error::{ProjectError, Result};

use super::Project;

impl Project {
    /// Load a project from a directory.
    pub fn load(_path: &Path) -> Result<Self> {
        // TODO: Implement in Phase 2
        Err(ProjectError::NotFound("Not implemented".into()).into())
    }
}
