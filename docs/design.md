# Podcast-Gen Technical Design

## Module Structure

```
podcast-gen/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library root (for testing/reuse)
│   ├── cli/
│   │   ├── mod.rs           # CLI module root
│   │   ├── commands.rs      # Clap command definitions
│   │   └── handlers.rs      # Command handlers
│   ├── project/
│   │   ├── mod.rs           # Project module root
│   │   ├── model.rs         # Project data structures
│   │   ├── loader.rs        # Load project from disk
│   │   └── writer.rs        # Save project to disk
│   ├── template/
│   │   ├── mod.rs           # Template module root
│   │   ├── registry.rs      # Template discovery/listing
│   │   └── expander.rs      # Template instantiation
│   ├── speaker/
│   │   ├── mod.rs           # Speaker module root
│   │   ├── model.rs         # Speaker data structures
│   │   └── voice.rs         # Voice profile mapping
│   ├── dialog/
│   │   ├── mod.rs           # Dialog module root
│   │   ├── client.rs        # dialog-gen HTTP client
│   │   ├── model.rs         # Dialog data structures
│   │   └── parser.rs        # Parse dialog text to segments
│   ├── audio/
│   │   ├── mod.rs           # Audio module root
│   │   ├── client.rs        # AllTalk HTTP client
│   │   ├── renderer.rs      # Segment rendering logic
│   │   └── assembler.rs     # Audio stitching
│   ├── workflow/
│   │   ├── mod.rs           # Workflow module root
│   │   ├── orchestrator.rs  # Pipeline coordination
│   │   └── state.rs         # Workflow state machine
│   ├── config/
│   │   ├── mod.rs           # Config module root
│   │   └── settings.rs      # Global settings
│   └── error.rs             # Error types
├── templates/               # Built-in templates
│   ├── two-person-podcast/
│   ├── three-person-podcast/
│   └── narration/
├── tests/                   # Integration tests
│   ├── cli_tests.rs
│   ├── workflow_tests.rs
│   └── fixtures/
└── docs/                    # Documentation
```

## Core Data Models

### Project Model

```rust
/// Root project configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub version: String,
    pub template: String,
    pub speakers: Vec<Speaker>,
    pub scenario: Scenario,
    pub settings: ProjectSettings,
    pub metadata: ProjectMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub dialog_gen_url: String,      // default: http://localhost:8090
    pub alltalk_url: String,         // default: http://localhost:7851
    pub output_format: AudioFormat,
    pub sample_rate: u32,            // default: 24000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub generation_count: u32,
}
```

### Speaker Model

```rust
/// A speaker/character with voice configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speaker {
    pub id: String,                  // unique identifier
    pub name: String,                // display name
    pub role: SpeakerRole,
    pub personality: Personality,
    pub voice: VoiceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpeakerRole {
    Host,
    CoHost,
    Guest,
    Narrator,
    Character { description: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    pub background: String,
    pub traits: Vec<String>,
    pub speaking_style: String,
    pub motivations: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    pub engine: TtsEngine,
    pub voice_id: String,
    pub gender: Gender,
    pub accent: Option<String>,
    pub description: Option<String>,  // For Parler engine
    pub settings: VoiceSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TtsEngine {
    Parler,
    Piper,
    Xtts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceSettings {
    pub temperature: f32,            // default: 0.7
    pub speed: f32,                  // default: 1.0
    pub pause_after_ms: u32,         // default: 500
}
```

### Scenario Model

```rust
/// Scene/scenario configuration for dialog generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub title: String,
    pub setting: String,
    pub mood: Mood,
    pub goal: String,
    pub topic: String,               // The main idea/topic
    pub notes: Vec<String>,          // Director's notes
    pub generation: GenerationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Mood {
    Casual,
    Professional,
    Excited,
    Serious,
    Humorous,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    pub turns: u32,                  // Number of dialog exchanges
    pub model: String,               // LLM model name
    pub temperature: f32,            // LLM temperature
    pub edit_pass: bool,             // Apply LLM editing
}
```

### Dialog Model

```rust
/// Generated dialog with parsed segments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dialog {
    pub id: String,
    pub generated_at: DateTime<Utc>,
    pub segments: Vec<DialogSegment>,
    pub metadata: DialogMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogSegment {
    pub index: u32,
    pub speaker_id: String,
    pub text: String,
    pub emotion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogMetadata {
    pub model: String,
    pub turns: u32,
    pub temperature: f32,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub generation_time_ms: u64,
}
```

## API Clients

### dialog-gen Client

```rust
pub struct DialogGenClient {
    client: reqwest::Client,
    base_url: String,
}

impl DialogGenClient {
    /// Generate dialog from configuration
    pub async fn generate(&self, request: GenerateRequest) -> Result<GenerateResponse>;

    /// Apply LLM editing pass
    pub async fn edit(&self, request: EditRequest) -> Result<EditResponse>;

    /// Check service health
    pub async fn health(&self) -> Result<HealthStatus>;
}

#[derive(Debug, Serialize)]
pub struct GenerateRequest {
    pub speakers: Vec<SpeakerInput>,
    pub directions: DirectionsInput,
    pub prompt: String,
    pub config: GenerationConfig,
}

#[derive(Debug, Deserialize)]
pub struct GenerateResponse {
    pub dialog: String,              // Raw dialog text
    pub metadata: DialogMetadata,
}
```

### AllTalk Client

```rust
pub struct AllTalkClient {
    client: reqwest::Client,
    base_url: String,
}

impl AllTalkClient {
    /// Generate audio for a single segment
    pub async fn synthesize(&self, request: SynthesizeRequest) -> Result<Vec<u8>>;

    /// Check service health
    pub async fn health(&self) -> Result<HealthStatus>;

    /// List available voices
    pub async fn voices(&self) -> Result<Vec<VoiceInfo>>;
}

#[derive(Debug, Serialize)]
pub struct SynthesizeRequest {
    pub text: String,
    pub engine: TtsEngine,
    pub voice_id: String,
    pub description: Option<String>,
}
```

## CLI Interface

### Command Structure

```
podgen <COMMAND>

Commands:
  new       Create a new project from template
  generate  Generate dialog from project scenario
  edit      Edit generated dialog (manual or LLM)
  render    Render dialog to audio
  run       Run complete pipeline (generate + render)
  preview   Preview audio output
  templates List available templates
  voices    List available TTS voices
  help      Print help

Global Options:
  -c, --config <FILE>    Config file path
  -v, --verbose          Enable verbose output
  -q, --quiet            Suppress non-error output
```

### Command Details

```
podgen new [OPTIONS] <NAME>

Arguments:
  <NAME>  Project name

Options:
  -t, --template <TEMPLATE>  Template to use [default: two-person-podcast]
  -o, --output <DIR>         Output directory [default: .]
  --topic <TOPIC>            Initial topic/idea

---

podgen generate [OPTIONS]

Options:
  -p, --project <DIR>    Project directory [default: .]
  --turns <N>            Override number of turns
  --no-edit              Skip LLM editing pass

---

podgen render [OPTIONS]

Options:
  -p, --project <DIR>    Project directory [default: .]
  -o, --output <FILE>    Output audio file
  --format <FORMAT>      Audio format (wav, mp3) [default: wav]
  --segment-only         Render segments without stitching

---

podgen run [OPTIONS]

Options:
  -p, --project <DIR>    Project directory [default: .]
  -o, --output <FILE>    Output audio file
  --regenerate           Force regenerate dialog
```

## Workflow State Machine

```
                    ┌─────────────────┐
                    │   Initialized   │
                    └────────┬────────┘
                             │ configure
                             ▼
                    ┌─────────────────┐
        ┌──────────│   Configured    │
        │          └────────┬────────┘
        │                   │ generate
        │                   ▼
        │          ┌─────────────────┐
        │          │ DialogGenerated │◀──────────┐
        │          └────────┬────────┘           │
        │                   │ render             │ regenerate
        │                   ▼                    │
        │          ┌─────────────────┐           │
        │          │ AudioRendering  │───────────┘
        │          └────────┬────────┘
        │                   │ complete
        │                   ▼
        │          ┌─────────────────┐
        └─────────▶│    Complete     │
       error       └─────────────────┘
        │
        ▼
┌─────────────────┐
│     Failed      │
└─────────────────┘
```

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum PodgenError {
    #[error("Project error: {0}")]
    Project(#[from] ProjectError),

    #[error("Template error: {0}")]
    Template(#[from] TemplateError),

    #[error("Dialog generation error: {0}")]
    DialogGen(#[from] DialogGenError),

    #[error("Audio rendering error: {0}")]
    Audio(#[from] AudioError),

    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("Project not found: {0}")]
    NotFound(String),

    #[error("Invalid project structure: {0}")]
    InvalidStructure(String),

    #[error("Missing required file: {0}")]
    MissingFile(String),
}

#[derive(Debug, thiserror::Error)]
pub enum DialogGenError {
    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),

    #[error("Generation failed: {0}")]
    GenerationFailed(String),

    #[error("Invalid response: {0}")]
    InvalidResponse(String),
}
```

## Testing Strategy

### Unit Tests

- Model serialization/deserialization
- Dialog parsing
- Template expansion
- Configuration validation

### Integration Tests

- CLI command execution
- Project creation from templates
- Full workflow execution (with mocked services)

### Test Fixtures

```
tests/fixtures/
├── projects/
│   ├── valid_project/
│   └── invalid_project/
├── templates/
│   └── test_template/
├── dialogs/
│   ├── sample_dialog.txt
│   └── expected_segments.json
└── responses/
    ├── dialog_gen_response.json
    └── alltalk_response.bin
```

## Configuration Files

### Global Config (`~/.config/podgen/config.toml`)

```toml
# Default service URLs
dialog_gen_url = "http://localhost:8090"
alltalk_url = "http://localhost:7851"

# Default output settings
output_format = "wav"
sample_rate = 24000

# Default generation settings
default_model = "llama3.2:latest"
default_temperature = 0.9
default_turns = 10
```

### Project Config (`project.yaml`)

```yaml
name: "My First Podcast"
version: "1.0"
template: "two-person-podcast"

speakers:
  - id: host
    name: Maya
    role: Host
    personality:
      background: "Tech journalist for 5 years"
      traits: ["curious", "enthusiastic"]
      speaking_style: "Casual, uses 'like' and 'honestly'"
      motivations: "Help listeners understand complex topics"
    voice:
      engine: parler
      voice_id: Lea
      gender: female
      description: "Lea's voice is warm and engaging..."
      settings:
        temperature: 0.7
        pause_after_ms: 500

  - id: cohost
    name: Dev
    role: CoHost
    personality:
      background: "Software engineer, podcast co-host"
      traits: ["analytical", "witty"]
      speaking_style: "Precise, occasional dry humor"
      motivations: "Share technical insights"
    voice:
      engine: parler
      voice_id: Jon
      gender: male
      description: "Jon's voice is clear and measured..."
      settings:
        temperature: 0.7
        pause_after_ms: 500

scenario:
  title: "Episode 1: AI and Creativity"
  setting: "Recording studio, casual atmosphere"
  mood: Casual
  goal: "Discuss how AI is changing creative work"
  topic: "The impact of AI on writers, artists, and musicians"
  notes:
    - "Keep it conversational"
    - "Include specific examples"
  generation:
    turns: 12
    model: "llama3.2:latest"
    temperature: 0.9
    edit_pass: true

settings:
  dialog_gen_url: "http://localhost:8090"
  alltalk_url: "http://localhost:7851"
  output_format: wav
  sample_rate: 24000
```

## Dependencies

```toml
[dependencies]
# CLI
clap = { version = "4", features = ["derive"] }

# Async
tokio = { version = "1", features = ["full"] }

# HTTP
reqwest = { version = "0.12", features = ["json"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"
toml = "0.8"

# Error handling
thiserror = "2"
anyhow = "1"

# Date/time
chrono = { version = "0.4", features = ["serde"] }

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# File system
dirs = "5"

[dev-dependencies]
tempfile = "3"
wiremock = "0.6"
assert_cmd = "2"
predicates = "3"
```
