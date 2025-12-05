//! Workflow orchestration.

use super::WorkflowState;
use crate::project::Project;

/// Orchestrates the complete generation workflow.
#[derive(Debug)]
pub struct Orchestrator {
    /// Current project.
    pub project: Project,

    /// Current workflow state.
    pub state: WorkflowState,
}

impl Orchestrator {
    /// Create a new orchestrator for the given project.
    pub const fn new(project: Project) -> Self {
        Self {
            project,
            state: WorkflowState::Initialized,
        }
    }

    // TODO: Implement run() method in Phase 6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orchestrator_new() {
        let project = Project::new("test", "two-person-podcast");
        let orchestrator = Orchestrator::new(project);
        assert!(matches!(orchestrator.state, WorkflowState::Initialized));
    }
}
