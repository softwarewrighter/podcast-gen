# Podcast-Gen

Generate podcasts, audiobooks, and audio dramas from ideas using AI-powered dialog generation and text-to-speech synthesis.

## Overview

Podcast-Gen integrates two upstream projects to create a complete content generation pipeline:

- **dialog-gen** - LLM-powered dialog generation using Ollama
- **alltalk-client-rs** - Text-to-speech synthesis via AllTalk v2

## Features

- **Two-person podcasts** (primary focus) - Generate natural conversations between hosts
- **Three-person podcasts** - Support for guest interviews or panel discussions
- **Video narration** - Single-voice narration for video content
- **Audiobooks** - Long-form narration with character voices
- **Audio dramas** - Multi-character dramatic productions

## Documentation

| Document | Description |
|----------|-------------|
| [Architecture](docs/architecture.md) | System design, components, and integration points |
| [Product Requirements](docs/prd.md) | Use cases, functional requirements, and constraints |
| [Technical Design](docs/design.md) | Module structure, data models, and API specifications |
| [Implementation Plan](docs/plan.md) | Phased development plan with TDD approach |
| [Status](docs/status.md) | Current progress and next steps |

## Current Status

**Phase 0: Foundation** - Complete

- Project structure and module scaffolding
- Error types and core data models
- CLI command definitions with stub handlers
- 42 passing tests
- Zero clippy warnings (pedantic + nursery lints)

See [status.md](docs/status.md) for detailed progress.

## Requirements

- Rust 2024 edition (rustc 1.89+)
- dialog-gen service (requires HTTP API - planned)
- AllTalk v2 service

## Installation

```bash
cargo install --path .
```

## Usage

```bash
# Create a new project from template
podgen new my-podcast --template two-person-podcast --topic "AI in healthcare"

# Generate dialog
podgen generate my-podcast/

# Render audio
podgen render my-podcast/ --output ./output/

# Run complete pipeline
podgen run my-podcast/
```

## Development

```bash
# Run tests
cargo test

# Check formatting
cargo fmt --check

# Run clippy with project lints
cargo clippy --all-targets

# Build
cargo build --release
```

## License

MIT
