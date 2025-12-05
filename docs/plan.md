# Podcast-Gen Implementation Plan

## Overview

This document outlines the implementation plan for podcast-gen, following TDD Red/Green methodology. Each phase includes specific deliverables, tests, and acceptance criteria.

## Phase 0: Foundation Setup

### 0.1 Project Structure

**Tasks:**
- [x] Initialize Cargo project
- [x] Create documentation structure
- [x] Set up .gitignore

**Deliverables:**
- Basic Cargo.toml with dependencies
- docs/ directory with core documents
- Comprehensive .gitignore

### 0.2 Development Environment

**Tasks:**
- [ ] Configure clippy lints
- [ ] Set up rustfmt
- [ ] Add CI-ready test structure
- [ ] Create initial lib.rs and module structure

**Tests:**
- `cargo build` succeeds
- `cargo test` passes (no tests yet)
- `cargo clippy` has no warnings
- `cargo fmt --check` passes

---

## Phase 1: Core Data Models

### 1.1 Error Types

**Tasks:**
- [ ] Define `PodgenError` enum
- [ ] Define sub-error types (Project, Template, Dialog, Audio, Config)
- [ ] Implement Display and Error traits

**Tests (Red first):**
```rust
#[test]
fn test_error_display() {
    let err = PodgenError::Project(ProjectError::NotFound("test".into()));
    assert!(err.to_string().contains("test"));
}
```

### 1.2 Speaker Model

**Tasks:**
- [ ] Define Speaker, SpeakerRole, Personality structs
- [ ] Define VoiceConfig, TtsEngine, VoiceSettings
- [ ] Implement Serialize/Deserialize
- [ ] Add validation

**Tests (Red first):**
```rust
#[test]
fn test_speaker_serialization() {
    let speaker = Speaker { ... };
    let yaml = serde_yaml::to_string(&speaker).unwrap();
    let deserialized: Speaker = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(speaker, deserialized);
}
```

### 1.3 Scenario Model

**Tasks:**
- [ ] Define Scenario, Mood, GenerationConfig structs
- [ ] Implement Serialize/Deserialize
- [ ] Add validation

**Tests (Red first):**
```rust
#[test]
fn test_scenario_defaults() {
    let config = GenerationConfig::default();
    assert_eq!(config.turns, 10);
    assert_eq!(config.temperature, 0.9);
}
```

### 1.4 Project Model

**Tasks:**
- [ ] Define Project, ProjectSettings, ProjectMetadata structs
- [ ] Implement Serialize/Deserialize
- [ ] Add validation

**Tests (Red first):**
```rust
#[test]
fn test_project_yaml_roundtrip() {
    let project = Project::new("test", "two-person-podcast");
    let yaml = project.to_yaml().unwrap();
    let loaded = Project::from_yaml(&yaml).unwrap();
    assert_eq!(project.name, loaded.name);
}
```

### 1.5 Dialog Model

**Tasks:**
- [ ] Define Dialog, DialogSegment, DialogMetadata structs
- [ ] Implement parsing from text format
- [ ] Implement Serialize/Deserialize

**Tests (Red first):**
```rust
#[test]
fn test_dialog_parsing() {
    let text = "Maya: Hello!\nDev: Hi there!";
    let dialog = Dialog::parse(text).unwrap();
    assert_eq!(dialog.segments.len(), 2);
}
```

---

## Phase 2: Project Management

### 2.1 Project Loader

**Tasks:**
- [ ] Implement `Project::load(path)`
- [ ] Handle missing files gracefully
- [ ] Validate loaded project

**Tests (Red first):**
```rust
#[test]
fn test_load_valid_project() {
    let project = Project::load("tests/fixtures/valid_project").unwrap();
    assert_eq!(project.name, "Test Project");
}

#[test]
fn test_load_missing_project() {
    let result = Project::load("nonexistent");
    assert!(matches!(result, Err(PodgenError::Project(ProjectError::NotFound(_)))));
}
```

### 2.2 Project Writer

**Tasks:**
- [ ] Implement `Project::save(path)`
- [ ] Create directory structure
- [ ] Write all config files

**Tests (Red first):**
```rust
#[test]
fn test_save_project() {
    let project = Project::new("test", "two-person-podcast");
    let temp = tempfile::tempdir().unwrap();
    project.save(temp.path()).unwrap();
    assert!(temp.path().join("project.yaml").exists());
}
```

### 2.3 Template System

**Tasks:**
- [ ] Define Template struct
- [ ] Implement built-in template loading
- [ ] Implement template expansion/instantiation
- [ ] Create two-person-podcast template

**Tests (Red first):**
```rust
#[test]
fn test_list_templates() {
    let templates = Template::list_builtin();
    assert!(templates.iter().any(|t| t.name == "two-person-podcast"));
}

#[test]
fn test_expand_template() {
    let template = Template::load("two-person-podcast").unwrap();
    let project = template.expand("My Podcast", None).unwrap();
    assert_eq!(project.speakers.len(), 2);
}
```

---

## Phase 3: dialog-gen Integration

### 3.1 dialog-gen HTTP API (Upstream Work)

**Note:** Requires changes to dialog-gen project

**Tasks:**
- [ ] Add HTTP server mode to dialog-gen
- [ ] Implement `POST /api/generate` endpoint
- [ ] Implement `POST /api/edit` endpoint
- [ ] Implement `GET /api/health` endpoint
- [ ] Add JSON request/response support

### 3.2 dialog-gen Client

**Tasks:**
- [ ] Implement DialogGenClient struct
- [ ] Implement generate() method
- [ ] Implement edit() method
- [ ] Implement health() method
- [ ] Add retry logic

**Tests (Red first, with mocks):**
```rust
#[tokio::test]
async fn test_dialog_gen_client_generate() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/generate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(...))
        .mount(&mock_server)
        .await;

    let client = DialogGenClient::new(&mock_server.uri());
    let response = client.generate(request).await.unwrap();
    assert!(!response.dialog.is_empty());
}
```

### 3.3 Dialog Parser

**Tasks:**
- [ ] Parse dialog text to DialogSegment list
- [ ] Handle speaker name extraction
- [ ] Handle multi-line segments
- [ ] Detect emotion hints if present

**Tests (Red first):**
```rust
#[test]
fn test_parse_simple_dialog() {
    let text = "Maya: First line.\nDev: Response here.";
    let segments = parse_dialog(text).unwrap();
    assert_eq!(segments[0].speaker_id, "maya");
    assert_eq!(segments[0].text, "First line.");
}
```

---

## Phase 4: AllTalk Integration

### 4.1 AllTalk Client

**Tasks:**
- [ ] Implement AllTalkClient struct
- [ ] Implement synthesize() method
- [ ] Implement health() method
- [ ] Implement voices() method

**Tests (Red first, with mocks):**
```rust
#[tokio::test]
async fn test_alltalk_client_synthesize() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tts-generate"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(wav_bytes))
        .mount(&mock_server)
        .await;

    let client = AllTalkClient::new(&mock_server.uri());
    let audio = client.synthesize(request).await.unwrap();
    assert!(!audio.is_empty());
}
```

### 4.2 Audio Renderer

**Tasks:**
- [ ] Implement segment rendering
- [ ] Map speakers to voice configs
- [ ] Track render progress
- [ ] Handle render failures

**Tests (Red first):**
```rust
#[tokio::test]
async fn test_render_segment() {
    let renderer = AudioRenderer::new(mock_client);
    let segment = DialogSegment { ... };
    let voice = VoiceConfig { ... };
    let audio = renderer.render_segment(&segment, &voice).await.unwrap();
    assert!(!audio.is_empty());
}
```

### 4.3 Audio Assembler

**Tasks:**
- [ ] Implement segment concatenation
- [ ] Add silence/pause insertion
- [ ] Generate final WAV output

**Tests (Red first):**
```rust
#[test]
fn test_assemble_audio() {
    let segments = vec![audio1, audio2];
    let pauses = vec![500, 500];
    let result = assemble_audio(&segments, &pauses, 24000).unwrap();
    // Verify WAV header and duration
}
```

---

## Phase 5: CLI Implementation

### 5.1 CLI Framework

**Tasks:**
- [ ] Define Clap command structure
- [ ] Implement global options
- [ ] Add help text

**Tests (Red first):**
```rust
#[test]
fn test_cli_parse_new() {
    let args = Cli::parse_from(["podgen", "new", "my-project"]);
    assert!(matches!(args.command, Commands::New { name } if name == "my-project"));
}
```

### 5.2 Command: new

**Tasks:**
- [ ] Implement `podgen new` command
- [ ] Accept template selection
- [ ] Create project directory
- [ ] Expand template

**Tests (Red first):**
```rust
#[test]
fn test_cmd_new_creates_project() {
    let temp = tempfile::tempdir().unwrap();
    let result = cmd::new("test-project", "two-person-podcast", temp.path());
    assert!(result.is_ok());
    assert!(temp.path().join("test-project/project.yaml").exists());
}
```

### 5.3 Command: generate

**Tasks:**
- [ ] Implement `podgen generate` command
- [ ] Load project
- [ ] Call dialog-gen API
- [ ] Save generated dialog

**Tests (Red first):**
```rust
#[tokio::test]
async fn test_cmd_generate() {
    // With mocked dialog-gen server
    let result = cmd::generate(project_path, &mock_client).await;
    assert!(result.is_ok());
    assert!(project_path.join("dialog/generated").exists());
}
```

### 5.4 Command: render

**Tasks:**
- [ ] Implement `podgen render` command
- [ ] Load project and dialog
- [ ] Render all segments
- [ ] Assemble final audio

**Tests (Red first):**
```rust
#[tokio::test]
async fn test_cmd_render() {
    // With mocked alltalk server
    let result = cmd::render(project_path, output_path, &mock_client).await;
    assert!(result.is_ok());
    assert!(output_path.exists());
}
```

### 5.5 Command: run

**Tasks:**
- [ ] Implement `podgen run` command
- [ ] Chain generate + render
- [ ] Handle incremental updates

**Tests (Red first):**
```rust
#[tokio::test]
async fn test_cmd_run_full_pipeline() {
    // With all mocked servers
    let result = cmd::run(project_path, output_path, &clients).await;
    assert!(result.is_ok());
}
```

### 5.6 Command: templates

**Tasks:**
- [ ] Implement `podgen templates` command
- [ ] List built-in templates
- [ ] Show template descriptions

**Tests:**
```rust
#[test]
fn test_cmd_templates_lists_all() {
    let output = cmd::templates();
    assert!(output.contains("two-person-podcast"));
}
```

---

## Phase 6: Workflow Orchestration

### 6.1 State Machine

**Tasks:**
- [ ] Define WorkflowState enum
- [ ] Implement state transitions
- [ ] Add state persistence
- [ ] Handle recovery

**Tests (Red first):**
```rust
#[test]
fn test_workflow_state_transitions() {
    let mut state = WorkflowState::Initialized;
    state = state.configure().unwrap();
    assert!(matches!(state, WorkflowState::Configured));
}
```

### 6.2 Orchestrator

**Tasks:**
- [ ] Implement Orchestrator struct
- [ ] Coordinate pipeline steps
- [ ] Track progress
- [ ] Handle errors and rollback

**Tests (Red first):**
```rust
#[tokio::test]
async fn test_orchestrator_full_run() {
    let orchestrator = Orchestrator::new(project, clients);
    let result = orchestrator.run().await;
    assert!(matches!(result.state, WorkflowState::Complete));
}
```

---

## Phase 7: Polish and Documentation

### 7.1 Error Messages

**Tasks:**
- [ ] Improve error message clarity
- [ ] Add suggestions for common errors
- [ ] Include context in errors

### 7.2 Progress Reporting

**Tasks:**
- [ ] Add progress bars for long operations
- [ ] Show status updates
- [ ] Verbose mode output

### 7.3 Documentation

**Tasks:**
- [ ] Update README.md
- [ ] Add usage examples
- [ ] Document configuration options

---

## Acceptance Criteria per Phase

### Phase 1 Complete When:
- All model types defined and tested
- Serialization roundtrips work
- `cargo clippy` clean
- `cargo test` passes

### Phase 2 Complete When:
- Projects can be created, saved, loaded
- Templates expand correctly
- Test fixtures established

### Phase 3 Complete When:
- dialog-gen API is implemented (upstream)
- Client successfully generates dialog
- Parser handles edge cases

### Phase 4 Complete When:
- AllTalk client renders audio
- Audio assembly produces valid WAV
- End-to-end audio generation works

### Phase 5 Complete When:
- All CLI commands implemented
- Integration tests pass
- Error handling complete

### Phase 6 Complete When:
- Full pipeline runs reliably
- State recovery works
- Progress reporting functional

### Phase 7 Complete When:
- Documentation complete
- Examples provided
- Ready for release

---

## Dependencies and Blockers

### External Dependencies
- **dialog-gen HTTP API**: Must be implemented before Phase 3.3
- **AllTalk server**: Required for Phase 4 integration tests
- **Ollama**: Required for end-to-end testing

### Internal Dependencies
- Phase 1 required before all others
- Phase 2 required before Phases 3-6
- Phases 3 and 4 can proceed in parallel
- Phase 5 requires Phases 3 and 4
- Phase 6 requires Phase 5

---

## TDD Workflow Reminder

For each feature:

1. **Red**: Write a failing test that defines the expected behavior
2. **Green**: Write the minimum code to make the test pass
3. **Refactor**: Clean up while keeping tests green

Before each commit:
- `cargo fmt`
- `cargo clippy -- -D warnings`
- `cargo test`
- Update documentation if needed
