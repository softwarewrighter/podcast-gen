# Podcast-Gen Architecture

## Overview

Podcast-Gen is a Rust application that orchestrates the complete workflow from idea to finished audio content. It integrates two existing services:

1. **dialog-gen** - LLM-based dialog generation using Ollama
2. **alltalk-client-rs** - Text-to-speech synthesis using AllTalk v2 backend

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                              Podcast-Gen                                     │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────┐    ┌──────────────┐    ┌─────────────┐    ┌────────────┐ │
│  │  CLI / UI   │───▶│   Workflow   │───▶│   Dialog    │───▶│   Audio    │ │
│  │  (Input)    │    │  Orchestrator│    │  Generator  │    │  Renderer  │ │
│  └─────────────┘    └──────────────┘    └─────────────┘    └────────────┘ │
│                                                │                 │         │
│                                                ▼                 ▼         │
│                                         ┌───────────┐     ┌──────────┐    │
│                                         │dialog-gen │     │alltalk   │    │
│                                         │  (HTTP)   │     │ (HTTP)   │    │
│                                         └───────────┘     └──────────┘    │
│                                                │                 │         │
└────────────────────────────────────────────────┼─────────────────┼─────────┘
                                                 │                 │
                                                 ▼                 ▼
                                          ┌───────────┐     ┌──────────────┐
                                          │  Ollama   │     │ AllTalk v2   │
                                          │  (LLM)    │     │ (TTS Engine) │
                                          └───────────┘     └──────────────┘
```

## Component Breakdown

### 1. User Interface Layer

Two interfaces are planned:

#### CLI (`podgen`)
- Primary interface for scripting and automation
- Template-based project creation
- YAML/TOML configuration
- Progress reporting

#### Web UI (Yew/WASM) - Future
- Browser-based project management
- Real-time preview
- Voice sample playback
- Visual timeline editor

### 2. Workflow Orchestrator

The central coordination component that:
- Manages the complete generation pipeline
- Handles state transitions
- Coordinates between dialog-gen and alltalk APIs
- Manages intermediate artifacts

```
┌───────────────────────────────────────────────────────────────────┐
│                     Workflow States                               │
├───────────────────────────────────────────────────────────────────┤
│  Init → Configure → Generate Dialog → Edit → Render Audio → Done │
│                         │         │                              │
│                         ▼         ▼                              │
│                    [Regenerate] [Manual Edit]                    │
└───────────────────────────────────────────────────────────────────┘
```

### 3. Project Model

A project encapsulates all configuration and output:

```
project/
├── project.yaml           # Project metadata & settings
├── speakers/
│   ├── speaker1.yaml      # Voice profile + TTS config
│   └── speaker2.yaml
├── scenario/
│   ├── directions.yaml    # Scene direction
│   └── prompt.yaml        # Initial prompt/idea
├── dialog/
│   ├── generated/         # Raw LLM output
│   └── edited/            # Human-edited versions
├── audio/
│   ├── segments/          # Individual TTS renders
│   └── final/             # Stitched output
└── metadata/
    └── generation.yaml    # Stats, timestamps, model info
```

### 4. Dialog Generation Service

Wraps dialog-gen capabilities via HTTP API:

**Required dialog-gen Enhancement**: Add HTTP server mode
- `POST /api/generate` - Generate dialog from config
- `POST /api/edit` - Apply LLM-based editing
- `GET /api/health` - Health check

### 5. Audio Rendering Service

Leverages alltalk-client-rs:

- Uses existing `Script` model for TTS orchestration
- Maps podcast-gen speakers to alltalk voice profiles
- Manages segment rendering and timeline assembly
- Handles final audio stitching

### 6. Voice Profile System

Maps speakers to TTS configurations:

```yaml
speaker:
  name: "Alex"
  gender: male
  accent: american
  tts:
    engine: parler
    voice_id: "Jon"
    description: "A warm, conversational male voice..."
    settings:
      temperature: 0.7
```

## Integration Points

### dialog-gen Integration

Current state: CLI-only tool
Required changes for integration:
1. Add HTTP server mode with JSON API
2. Support JSON input/output (in addition to text files)
3. Return structured dialog objects

### alltalk-client-rs Integration

Current state: CLI + Web UI with HTTP proxy
Integration approach:
1. Use `tts-spec-model` types directly (shared dependency)
2. Call alltalk API via HTTP (same as tts-web-ui does)
3. Potentially extract shared library for reuse

## Data Flow

### Complete Generation Flow

```
1. User provides: idea, template, voice preferences
                           │
                           ▼
2. Template expands to: speaker configs, directions, prompt
                           │
                           ▼
3. dialog-gen generates: raw dialog text
                           │
                           ▼
4. Optional: LLM editing pass for polish
                           │
                           ▼
5. Dialog parsed to: structured script segments
                           │
                           ▼
6. Each segment sent to: AllTalk TTS
                           │
                           ▼
7. Audio segments assembled: timeline with pauses
                           │
                           ▼
8. Final output: single audio file (WAV/MP3)
```

## Technology Stack

| Layer | Technology |
|-------|------------|
| Language | Rust 2024 Edition |
| Async Runtime | Tokio |
| CLI Framework | Clap |
| HTTP Client | Reqwest |
| Serialization | Serde (YAML, JSON, TOML) |
| Web UI (future) | Yew + WASM |
| Audio | (via alltalk) |

## External Dependencies

| Service | Purpose | Protocol |
|---------|---------|----------|
| dialog-gen | Script generation | HTTP (new API) |
| alltalk-client-rs | TTS orchestration | HTTP |
| Ollama | LLM inference | HTTP (via dialog-gen) |
| AllTalk v2 | TTS synthesis | HTTP (via alltalk-client) |

## Scalability Considerations

- **Stateless design**: All state in project files
- **Async throughout**: Non-blocking I/O for all HTTP calls
- **Incremental generation**: Re-render only changed segments
- **Caching**: Cache voice samples and intermediate audio

## Security Considerations

- No direct user input to LLM prompts (use templates)
- Validate all external API responses
- Sanitize file paths from project configs
- No secrets in project files (use environment variables)
