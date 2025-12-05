//! Template registry and loading.

use crate::error::{Result, TemplateError};
use crate::project::Project;

/// A project template.
#[derive(Debug, Clone)]
pub struct Template {
    /// Template name.
    pub name: String,

    /// Template description.
    pub description: String,

    /// Number of speakers in this template.
    pub speaker_count: usize,
}

impl Template {
    /// List all built-in templates.
    pub fn list_builtin() -> Vec<Self> {
        vec![
            Self {
                name: "two-person-podcast".to_string(),
                description: "Two hosts discussing a topic".to_string(),
                speaker_count: 2,
            },
            Self {
                name: "three-person-podcast".to_string(),
                description: "Three hosts or two hosts with a guest".to_string(),
                speaker_count: 3,
            },
            Self {
                name: "narration".to_string(),
                description: "Single narrator for video or audiobook".to_string(),
                speaker_count: 1,
            },
        ]
    }

    /// Load a template by name.
    pub fn load(name: &str) -> Result<Self> {
        Self::list_builtin()
            .into_iter()
            .find(|t| t.name == name)
            .ok_or_else(|| TemplateError::NotFound(name.to_string()).into())
    }

    /// Expand this template into a new project.
    pub fn expand(&self, name: &str, _topic: Option<&str>) -> Result<Project> {
        let project = Project::new(name, &self.name);

        // TODO: Add default speakers based on template
        // TODO: Set scenario based on topic

        Ok(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_builtin_templates() {
        let templates = Template::list_builtin();
        assert!(templates.iter().any(|t| t.name == "two-person-podcast"));
        assert!(templates.iter().any(|t| t.name == "narration"));
    }

    #[test]
    fn test_load_existing_template() {
        let template = Template::load("two-person-podcast");
        assert!(template.is_ok());
        assert_eq!(template.unwrap().speaker_count, 2);
    }

    #[test]
    fn test_load_nonexistent_template() {
        let template = Template::load("nonexistent");
        assert!(template.is_err());
    }

    #[test]
    fn test_expand_template() {
        let template = Template::load("two-person-podcast").unwrap();
        let project = template.expand("My Podcast", None).unwrap();
        assert_eq!(project.name, "My Podcast");
        assert_eq!(project.template, "two-person-podcast");
    }
}
