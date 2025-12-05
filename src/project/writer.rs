//! Project writing to disk.

use std::path::Path;

use crate::error::Result;

use super::Project;

impl Project {
    /// Save the project to a directory.
    ///
    /// Creates the project directory structure and writes configuration files.
    pub fn save(&self, path: &Path) -> Result<()> {
        // TODO: Implement in Phase 2
        // Will create directory structure:
        //   path/
        //   ├── project.yaml
        //   ├── speakers/
        //   ├── scenario/
        //   ├── dialog/
        //   └── audio/
        tracing::debug!("Saving project '{}' to {:?}", self.name, path);
        Ok(())
    }
}
