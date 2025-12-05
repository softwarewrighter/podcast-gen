# Podcast-Gen Product Requirements Document

## Vision

Podcast-Gen enables content creators to generate professional-quality audio content (podcasts, audiobooks, audio dramas, video narrations) from a simple idea or outline, using AI-powered dialog generation and text-to-speech synthesis.

## Problem Statement

Creating audio content today requires:
1. Writing complete scripts manually
2. Recording with real voices (expensive, time-consuming)
3. Or using basic TTS tools (robotic, single-voice)

Creators need a streamlined workflow that:
- Generates natural-sounding dialog between distinct characters
- Produces high-quality synthesized audio
- Supports various content formats

## Target Users

**Primary**: Content creators who want to produce:
- Two or three person podcasts
- Video narrations with multiple speakers
- Audiobooks with narrator and character voices
- Audio dramas with cast of characters

**Secondary**: Developers building audio content pipelines

## Use Cases

### UC1: Two-Person Podcast (Primary)

**Actor**: Podcast creator
**Goal**: Generate a 5-10 minute podcast episode

**Flow**:
1. Select "2-person podcast" template
2. Configure speakers (names, genders, accents)
3. Provide episode topic/idea
4. Generate dialog
5. Review and optionally edit
6. Generate audio
7. Export final MP3/WAV

**Example**:
```
Template: Two hosts discussing tech
Speakers:
  - Maya: Female, American, enthusiastic
  - Dev: Male, British, analytical
Topic: "The future of AI in creative work"
Output: 8-minute podcast episode
```

### UC2: Video Narration

**Actor**: Video creator
**Goal**: Add narration track to a video

**Flow**:
1. Select "narration" template
2. Configure single narrator voice
3. Provide narration script or outline
4. Generate/refine narration text
5. Generate audio at desired pace
6. Export WAV for video editing

### UC3: Audiobook Chapter

**Actor**: Author/Publisher
**Goal**: Generate audiobook chapter

**Flow**:
1. Select "audiobook" template
2. Configure narrator + character voices
3. Input chapter text or outline
4. Map characters to voices
5. Generate audio with appropriate pacing
6. Export as chapter audio file

### UC4: Audio Drama Scene

**Actor**: Audio drama producer
**Goal**: Produce dramatic scene with multiple characters

**Flow**:
1. Select "drama" template
2. Configure 3-5 character voices
3. Provide scene description/outline
4. Generate dramatic dialog
5. Add direction for emotion/pacing
6. Generate audio with sound design markers
7. Export with cues for SFX

## Functional Requirements

### FR1: Project Management

| ID | Requirement | Priority |
|----|-------------|----------|
| FR1.1 | Create new project from template | P0 |
| FR1.2 | Save/load project state | P0 |
| FR1.3 | List available templates | P0 |
| FR1.4 | Clone existing project | P1 |
| FR1.5 | Export project as portable archive | P2 |

### FR2: Speaker Configuration

| ID | Requirement | Priority |
|----|-------------|----------|
| FR2.1 | Define speaker name and role | P0 |
| FR2.2 | Select speaker gender | P0 |
| FR2.3 | Select voice accent/style | P0 |
| FR2.4 | Map speaker to TTS engine/voice | P0 |
| FR2.5 | Preview speaker voice sample | P1 |
| FR2.6 | Clone voice from audio sample | P2 |

### FR3: Dialog Generation

| ID | Requirement | Priority |
|----|-------------|----------|
| FR3.1 | Generate dialog from topic/idea | P0 |
| FR3.2 | Configure number of exchanges/turns | P0 |
| FR3.3 | Set tone/mood for generation | P0 |
| FR3.4 | Regenerate specific sections | P1 |
| FR3.5 | Apply LLM editing pass | P1 |
| FR3.6 | Manual dialog editing | P0 |

### FR4: Audio Rendering

| ID | Requirement | Priority |
|----|-------------|----------|
| FR4.1 | Render dialog to audio segments | P0 |
| FR4.2 | Configure pauses between segments | P0 |
| FR4.3 | Stitch segments into single file | P0 |
| FR4.4 | Export as WAV | P0 |
| FR4.5 | Export as MP3 | P1 |
| FR4.6 | Preview individual segments | P1 |

### FR5: Templates

| ID | Requirement | Priority |
|----|-------------|----------|
| FR5.1 | Two-person podcast template | P0 |
| FR5.2 | Three-person podcast template | P1 |
| FR5.3 | Single narrator template | P1 |
| FR5.4 | Audio drama template | P2 |
| FR5.5 | Custom template creation | P2 |

### FR6: CLI Interface

| ID | Requirement | Priority |
|----|-------------|----------|
| FR6.1 | `podgen new` - create project | P0 |
| FR6.2 | `podgen generate` - generate dialog | P0 |
| FR6.3 | `podgen render` - render audio | P0 |
| FR6.4 | `podgen run` - full pipeline | P0 |
| FR6.5 | `podgen preview` - audio preview | P1 |
| FR6.6 | `podgen templates` - list templates | P0 |

## Non-Functional Requirements

### NFR1: Performance

| ID | Requirement | Target |
|----|-------------|--------|
| NFR1.1 | Dialog generation latency | < 30s for 10 turns |
| NFR1.2 | Audio segment render time | < 5s per segment |
| NFR1.3 | Full podcast generation | < 5 min for 10 min audio |

### NFR2: Quality

| ID | Requirement | Target |
|----|-------------|--------|
| NFR2.1 | Dialog naturalness | Passes human review |
| NFR2.2 | Audio quality | 24kHz minimum sample rate |
| NFR2.3 | Voice distinctiveness | Clearly distinguishable speakers |

### NFR3: Usability

| ID | Requirement | Target |
|----|-------------|--------|
| NFR3.1 | Project creation | < 2 min from idea to config |
| NFR3.2 | Learning curve | Productive in < 30 min |
| NFR3.3 | Error messages | Clear, actionable guidance |

### NFR4: Reliability

| ID | Requirement | Target |
|----|-------------|--------|
| NFR4.1 | Graceful degradation | Continue if one service down |
| NFR4.2 | State recovery | Resume from any failed step |
| NFR4.3 | Idempotent operations | Safe to retry any step |

## Constraints

### Technical Constraints

- **Rust 2024 Edition**: Consistent with existing projects
- **Ollama dependency**: Requires local Ollama server for dialog-gen
- **AllTalk dependency**: Requires AllTalk v2 server for TTS
- **File-based state**: No database required

### Business Constraints

- **Open source**: MIT or Apache 2.0 license
- **Local-first**: No cloud services required
- **Privacy**: No data sent to external services (except configured LLM/TTS)

## Success Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Time to first podcast | < 10 min | End-to-end timing |
| Dialog quality | 4/5 rating | User feedback |
| Audio quality | 4/5 rating | User feedback |
| CLI usability | 4/5 rating | User feedback |

## Out of Scope (v1)

- Web UI (planned for v2)
- Cloud deployment
- Real-time collaboration
- Video generation
- Background music/SFX integration
- Streaming output
- Multi-language support

## Dependencies

| Dependency | Version | Status |
|------------|---------|--------|
| dialog-gen | - | Needs HTTP API |
| alltalk-client-rs | - | Ready |
| Ollama | 0.1+ | External |
| AllTalk v2 | - | External |

## Glossary

| Term | Definition |
|------|------------|
| Project | A complete podcast-gen configuration and its outputs |
| Template | Pre-configured project structure for common use cases |
| Speaker | A named character with associated voice configuration |
| Dialog | The generated text content before audio rendering |
| Segment | A single audio render of one speaker's line |
| Timeline | Ordered sequence of segments with timing |
