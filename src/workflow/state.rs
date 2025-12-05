//! Workflow state machine.

use serde::{Deserialize, Serialize};

/// Workflow state representing the current stage of generation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WorkflowState {
    /// Initial state, project created but not configured.
    Initialized,

    /// Project fully configured, ready for dialog generation.
    Configured,

    /// Dialog has been generated.
    DialogGenerated,

    /// Audio is being rendered.
    AudioRendering,

    /// Workflow completed successfully.
    Complete,

    /// Workflow failed.
    Failed {
        /// Error message.
        error: String,
    },
}

impl Default for WorkflowState {
    fn default() -> Self {
        Self::Initialized
    }
}

impl WorkflowState {
    /// Transition to configured state.
    pub fn configure(self) -> Result<Self, &'static str> {
        match self {
            Self::Initialized => Ok(Self::Configured),
            _ => Err("Can only configure from Initialized state"),
        }
    }

    /// Transition to dialog generated state.
    pub fn generate(self) -> Result<Self, &'static str> {
        match self {
            Self::Configured | Self::DialogGenerated => Ok(Self::DialogGenerated),
            _ => Err("Can only generate from Configured or DialogGenerated state"),
        }
    }

    /// Transition to audio rendering state.
    pub fn render(self) -> Result<Self, &'static str> {
        match self {
            Self::DialogGenerated => Ok(Self::AudioRendering),
            _ => Err("Can only render from DialogGenerated state"),
        }
    }

    /// Transition to complete state.
    pub fn complete(self) -> Result<Self, &'static str> {
        match self {
            Self::AudioRendering => Ok(Self::Complete),
            _ => Err("Can only complete from AudioRendering state"),
        }
    }

    /// Transition to failed state.
    #[must_use]
    pub fn fail(self, error: impl Into<String>) -> Self {
        Self::Failed {
            error: error.into(),
        }
    }

    /// Check if the workflow is in a terminal state.
    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Complete | Self::Failed { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_transitions() {
        let state = WorkflowState::Initialized;
        let state = state.configure().unwrap();
        assert!(matches!(state, WorkflowState::Configured));

        let state = state.generate().unwrap();
        assert!(matches!(state, WorkflowState::DialogGenerated));

        let state = state.render().unwrap();
        assert!(matches!(state, WorkflowState::AudioRendering));

        let state = state.complete().unwrap();
        assert!(matches!(state, WorkflowState::Complete));
    }

    #[test]
    fn test_invalid_transition() {
        let state = WorkflowState::Initialized;
        let result = state.generate();
        assert!(result.is_err());
    }

    #[test]
    fn test_fail_transition() {
        let state = WorkflowState::Configured;
        let state = state.fail("Something went wrong");
        assert!(
            matches!(state, WorkflowState::Failed { error } if error == "Something went wrong")
        );
    }

    #[test]
    fn test_is_terminal() {
        assert!(!WorkflowState::Initialized.is_terminal());
        assert!(!WorkflowState::Configured.is_terminal());
        assert!(WorkflowState::Complete.is_terminal());
        assert!(
            WorkflowState::Failed {
                error: "test".into()
            }
            .is_terminal()
        );
    }
}
