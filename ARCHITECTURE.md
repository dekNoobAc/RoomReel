# RoomReel — Architecture & Codebase Reference

## Overview

RoomReel is a **multi-agent AI pipeline** written in Rust. It takes a single room photo, runs it through a chain of AI agents, and produces a 15-second property-staging reel with a voiceover — fully automated.

```
Room Photo
    │
    ▼
[1] Image Understanding  →  room description (type, size, lighting, style)
    │
    ▼
[2] Persona Agent        →  target buyer persona
    │
    ▼
[3] Design Agent         →  staging plan (style, palette, furniture list)
    │
    ▼
[4] Scene Staging        →  edited room image (structure kept, furniture swapped)
    │
    ▼
[5] Story Agent          →  3-beat narrative script + hook (named character, sensory detail, emotional arc)
    │
    ▼
[6] Video Generation     →  15 s cinematic video 9:16 (image-to-video)
    │
    ▼
[7] Text-to-Speech       →  voiceover audio (hook + beats narration)
    │
    ▼
[8] Publisher Agent      →  social media caption + hashtags + CTA
    │
    ▼
[9] Download + Merge     →  final_reel.mp4 (video + audio, exactly 15 s)
```

---

## Tech Stack

| Layer | Technology |
|---|---|
| Language | Rust 2024 edition |
| Async runtime | Tokio 1 (full) |
| HTTP client | Reqwest 0.12 |
| Serialisation | Serde + serde_json |
| Logging | Tracing + tracing-subscriber |
| Video/Audio merge | ffmpeg (via `tokio::process::Command`) |
| LLM / Vision | Qwen Cloud — OpenAI-compatible endpoint |
| Image editing | DashScope — wan2.7-image-pro |
| Image-to-video | DashScope — happyhorse-1.1-i2v |
| TTS | DashScope — qwen3-tts-flash |

---

## Project Structure

```
backend/
├── Cargo.toml
├── .env                        # API keys & model config
├── room.jpg                    # Default input image
├── viewer.html                 # Reasoning trail visualizer (open after a run)
├── output.json                 # Full PipelineState snapshot (generated at runtime)
├── output/                     # Generated at runtime
│   ├── staged_room.png
│   ├── reel.mp4
│   ├── voiceover.wav
│   └── final_reel.mp4          # ← merged final output
└── src/
    ├── main.rs                 # Pipeline orchestrator (8 agents)
    ├── config.rs               # Config struct (loaded from env)
    ├── types.rs                # Shared data structs
    ├── llm.rs                  # OpenAI-compatible LLM client
    ├── dashscope.rs            # DashScope native API client
    ├── downloader.rs           # URL → local file downloader
    ├── merger.rs               # ffmpeg video+audio merge
    ├── utils.rs                # JSON extraction helpers
    └── agents/
        ├── mod.rs
        ├── image_understanding.rs
        ├── persona.rs
        ├── design.rs
        ├── staging.rs
        ├── story.rs
        ├── video_gen.rs
        ├── tts.rs
        └── publisher.rs
```

---

## Environment Variables (`.env`)

| Variable | Default | Description |
|---|---|---|
| `QWEN_API_KEY` | *(required)* | DashScope API key |
| `QWEN_ENDPOINT` | `https://dashscope-intl.aliyuncs.com/compatible-mode/v1/chat/completions` | OpenAI-compat endpoint |
| `QWEN_MODEL` | `qwen3.7-max` | Text LLM (persona, design, story) |
| `QWEN_VISION_MODEL` | `qwen3.7-plus` | Vision LLM (image understanding) |
| `DASHSCOPE_BASE_URL` | `https://dashscope-intl.aliyuncs.com` | DashScope native API base |
| `IMAGE_GEN_MODEL` | `wan2.7-image-pro` | Image editing model |
| `IMAGE_TO_VIDEO_MODEL` | `happyhorse-1.1-i2v` | Image-to-video model |
| `TTS_MODEL` | `qwen3-tts-flash` | TTS model |
| `TTS_VOICE` | `Cherry` | Default voice ID |

---

## Agents

### [1] Image Understanding — `agents/image_understanding.rs`

- **Input**: room photo path (local file or URL)
- **Model**: `qwen_vision_model` (qwen3.7-plus)
- **API**: OpenAI-compatible `/chat/completions` with image content
- **Output**: `RoomDescription`
- **How**: Converts local file to base64 data-URI; sends to vision LLM with structured JSON prompt; parses response with `extract_json`

### [2] Persona Agent — `agents/persona.rs`

- **Input**: `RoomDescription`
- **Model**: `qwen_model` (qwen3.7-max)
- **API**: OpenAI-compatible text chat
- **Output**: `PersonaOutput { persona, reasoning }`
- **How**: Prompt asks LLM to identify the ideal buyer persona for this room type and style

### [3] Design Agent — `agents/design.rs`

- **Input**: `RoomDescription`, `PersonaOutput`
- **Model**: `qwen_model`
- **API**: OpenAI-compatible text chat
- **Output**: `DesignOutput { style, palette, furniture_needed, reasoning }`
- **How**: Creates a staging plan — interior style, colour palette, list of furniture pieces to add

### [4] Scene Staging — `agents/staging.rs`

- **Input**: original image path, `DesignOutput`, `PersonaOutput`
- **Model**: `wan2.7-image-pro` (image editing mode)
- **API**: DashScope native async — `/api/v1/services/aigc/image-generation/generation`
- **Output**: URL of edited room image
- **How**: Converts image to base64 data-URI; builds an edit instruction that **keeps walls/floors/windows/ceiling/lighting** and only swaps furniture; polls task until `SUCCEEDED`; result URL at `output.choices[0].message.content[0].image`

### [5] Story Agent — `agents/story.rs`

- **Input**: `PersonaOutput`, `DesignOutput`
- **Model**: `qwen_model`
- **API**: OpenAI-compatible text chat
- **Output**: `StoryScript { character, hook, beats: Vec<StoryBeat>, emotional_arc }`
- **How**: Generates a 3-beat narrative with a hook line and per-beat narration text

### [6] Video Generation — `agents/video_gen.rs`

- **Input**: staged image URL, `StoryScript`
- **Model**: `happyhorse-1.1-i2v`
- **API**: DashScope native async — `/api/v1/services/aigc/video-generation/video-synthesis`
- **Output**: URL of 15-second 1080P video
- **How**: Builds a cinematic motion prompt from `story.beats[0].description`; submits async task; polls until `SUCCEEDED`; result URL at `output.video_url`
- **Parameters**: `resolution: 1080P`, `duration: 15`, `prompt_extend: true`

### [7] Text-to-Speech — `agents/tts.rs`

- **Input**: `StoryScript`, `PersonaOutput`, `Config`
- **Model**: `qwen3-tts-flash`
- **API**: DashScope native **synchronous** — `/api/v1/services/aigc/multimodal-generation/generation`
- **Output**: URL of audio file
- **How**: Concatenates `story.hook` + all `beat.narration` lines; picks voice by persona keyword
- **Voice selection**:
  | Persona keyword | Voice | Character |
  |---|---|---|
  | young / creative / professional | Cherry | Energetic English female |
  | family / parent | Ethan | Warm English male |
  | retir / senior | Serena | Calm English female |
  | *(default)* | `TTS_VOICE` env | Configurable |

### [8] Publisher Agent — `agents/publisher.rs`

- **Input**: `StoryScript`, `PersonaOutput`
- **Model**: `qwen_model` (qwen3.7-max)
- **API**: OpenAI-compatible text chat
- **Output**: `PublisherOutput { caption, hashtags, cta }`
- **How**: Generates a ready-to-post social media caption (2-3 punchy sentences), 8-12 hashtags, and a call-to-action line. No real API posting — pure content generation stub.
- **Saved to**: `output.json` → `publisher` field (surfaced in `viewer.html`)

---

## Core Modules

### `llm.rs` — LLM Client

Two methods over the OpenAI-compatible endpoint:

```
chat(system, user)              → text response   (uses qwen_model)
chat_vision(prompt, image_src)  → text response   (uses qwen_vision_model)
```

`image_src` accepts either a `data:image/...;base64,...` URI (local files) or an `https://` URL.

### `dashscope.rs` — DashScope Client

| Method | Type | Description |
|---|---|---|
| `submit_and_poll(path, body)` | async | Submit task + poll until SUCCEEDED/FAILED |
| `poll_task(task_id)` | async | Polls every 5 s (first 3x) then 10 s, max 60 attempts |
| `edit_image(image_src, prompt)` | async | Image editing via wan2.7-image-pro |
| `generate_video(image_url, prompt)` | async | Image-to-video via happyhorse-1.1-i2v |
| `synthesize_speech(text, voice)` | sync | TTS via qwen3-tts-flash |

All async tasks use the `X-DashScope-Async: enable` header pattern.

### `merger.rs` — ffmpeg Merge

```
merge(video_path, audio_path, output_path)
```

ffmpeg strategy:
- `-af apad` — pads audio with silence if shorter than video
- `-shortest` — clips output at video duration
- Result is always **exactly the video's length**
- Requires `ffmpeg` (`brew install ffmpeg`)

### `utils.rs` — JSON Helpers

```
strip_thinking(s)   → removes <think>...</think> blocks from LLM output
extract_json(s)     → strips thinking, handles ```json fences, falls back to {...} extraction
```

### `types.rs` — Data Structures

```
RoomDescription     { room_type, size, lighting, existing_furniture, style_cues, condition }
PersonaOutput       { persona, reasoning }
DesignOutput        { style, palette, furniture_needed, reasoning }
StoryBeat           { beat, description, narration }
StoryScript         { character, hook, beats, emotional_arc }
PublisherOutput     { caption, hashtags, cta }
PipelineState       { image_path, room_description, persona, design,
                      staged_image_url, story, video_url, audio_url, publisher }
```

`PipelineState` is serialised to `output.json` at the end of each run.

---

## API Patterns

### OpenAI-Compatible (LLM / Vision)

```
POST /compatible-mode/v1/chat/completions
Authorization: Bearer <QWEN_API_KEY>
Content-Type: application/json

{ "model": "...", "messages": [...] }
```

### DashScope Async (Image / Video)

```
POST /api/v1/services/aigc/...
Authorization: Bearer <QWEN_API_KEY>
X-DashScope-Async: enable

→ { "output": { "task_id": "..." } }

GET /api/v1/tasks/{task_id}
→ poll until task_status == "SUCCEEDED"
```

### DashScope Sync (TTS)

```
POST /api/v1/services/aigc/multimodal-generation/generation
Authorization: Bearer <QWEN_API_KEY>
(no async header)

→ { "output": { "audio": { "url": "..." } } }
```

---

## Running

```bash
# Default (uses backend/room.jpg)
cd backend && cargo run

# Custom image
cargo run -- /path/to/photo.jpg
cargo run -- https://example.com/room.jpg
```

**Prerequisites**: `ffmpeg` installed (`brew install ffmpeg` on macOS).

**Outputs** written to `backend/output/`:

| File | Contents |
|---|---|
| `staged_room.png` | Edited room image (structure preserved, furniture swapped) |
| `reel.mp4` | 15 s 1080P 9:16 video (no audio) |
| `voiceover.wav` | TTS narration audio |
| `final_reel.mp4` | Merged final reel — exactly 15 s, video + audio |
| `../output.json` | Full `PipelineState` snapshot (all agent outputs) |

**Reasoning trail viewer** — open after a run:

```bash
cd backend && npx serve .
# then open http://localhost:3000/viewer.html
```
