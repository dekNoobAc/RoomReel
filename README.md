# RoomReel — AI Real Estate Video Pipeline

> **One room photo. Eight AI agents. A 15-second 9:16 reel ready to post.**

> 🏁 **Submitted to: [Global AI Hackathon Series with Qwen Cloud](https://qwencloud-hackathon.devpost.com/) — Track 2: Content Creation**

RoomReel is a production-ready autonomous content generation system powered by **Qwen AI (Alibaba Cloud)**. Drop a room photo — a pipeline of specialised AI agents analyses the space, designs a staging brief, edits the room, writes a character-driven story, synthesises a voiceover, generates a 9:16 vertical video, and produces a social post — end to end, without manual intervention.

[![License: MIT](https://img.shields.io/badge/License-MIT-purple.svg)](./LICENSE)
[![Powered by Qwen](https://img.shields.io/badge/Powered%20by-Qwen%20AI-orange)](https://dashscope-intl.aliyuncs.com)
[![Docker](https://img.shields.io/badge/Docker-jfkongphop%2Froomreel--api-blue)](https://hub.docker.com/r/jfkongphop/roomreel-api)
[![Live API](https://img.shields.io/badge/Live%20API-online-brightgreen)](https://roomreel-vxfptqprfq.us-west-1.fcapp.run)
[![Frontend](https://img.shields.io/badge/Frontend-room--reel.vercel.app-black?logo=vercel)](https://room-reel.vercel.app/)

---

## Live Demo

[![RoomReel demo](./screen.png)](https://youtu.be/EGdHJ2Yr7-o)

| | |
|---|---|
| **Frontend** | [room-reel.vercel.app](https://room-reel.vercel.app/) |
| **Live API** | `https://roomreel-vxfptqprfq.us-west-1.fcapp.run` |
| **Demo Video** | [youtube.com/watch?v=EGdHJ2Yr7-o](https://youtu.be/EGdHJ2Yr7-o) |
| **Docker Image** | `docker pull jfkongphop/roomreel-api:latest` |

---

## Why RoomReel?

Real estate agents spend hours producing listing content — staging, photography, video editing, copywriting, social media. Every step is manual, disconnected, and expensive.

RoomReel **executes the entire content workflow autonomously** from a single photo.

- Analyses room type, lighting, furniture, and style from a photo using Qwen Vision
- Generates a target buyer persona and matching interior design brief
- Edits the room image via Wan2.7 image-to-image staging
- Writes a character-driven story script — no generic real-estate copy
- Synthesises a natural voiceover with Qwen TTS
- Generates a 15-second 9:16 vertical video via HappyHorse image-to-video
- Merges video + voiceover + WebVTT subtitles with ffmpeg
- Outputs a ready-to-post caption, hashtags, and CTA

The reader should understand within the first minute: **RoomReel is an autonomous AI content pipeline that happens to sell property**.

---

## Screenshots

| | |
|---|---|
| **Upload** | Drag-and-drop room photo or paste image URL |
| **Progress** | Animated 9-step agent tracker with live status |
| **Before / After** | Side-by-side original vs AI-staged room |
| **Video Player** | 9:16 phone-frame reel with subtitle track |
| **Reasoning Trail** | Full agent output — persona, design, storyboard, social post |

---

## Features

| Feature | Status |
|---------|--------|
| Multi-Agent Pipeline | ✅ |
| AI Room Staging (Wan2.7) | ✅ |
| Character Story Script | ✅ |
| Voice Synthesis (TTS) | ✅ |
| 15s 9:16 Video Generation | ✅ |
| Video + Audio Merge (ffmpeg) | ✅ |
| WebVTT Subtitles | ✅ |
| Social Post Generator | ✅ |
| REST API + Job Polling | ✅ |
| React Frontend | ✅ |
| Docker Deployment | ✅ |

---

## Qwen AI Services

| Service | Usage | Code Reference |
|---|---|---|
| **Qwen** (`qwen3.7-max`) | Persona, design, story, publisher agents | [`src/llm.rs`](./backend/src/llm.rs) |
| **Qwen Vision** (`qwen3.7-plus`) | Room analysis — type, lighting, furniture, style | [`src/agents/image_understanding.rs`](./backend/src/agents/image_understanding.rs) |
| **Wan2.7** (`wan2.7-image-pro`) | AI room staging via image editing | [`src/dashscope.rs`](./backend/src/dashscope.rs) |
| **HappyHorse** (`happyhorse-1.1-i2v`) | 15s 9:16 image-to-video generation | [`src/dashscope.rs`](./backend/src/dashscope.rs) |
| **Qwen TTS** (`qwen3-tts-flash`) | Voiceover synthesis from story script | [`src/dashscope.rs`](./backend/src/dashscope.rs) |

---

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     FRONTEND (React + Vite)                     │
│  Upload Zone (drag & drop / URL) → REST polling 2.5s            │
│  ProgressTracker · BeforeAfter · VideoPlayer · ReasoningTrail   │
└───────────────────────────┬─────────────────────────────────────┘
                            │ HTTP  (Vite proxy → :3000)
                            ▼
┌────────────────────────────────────────────────────────────────┐
│              BACKEND — Rust / Axum                             │
│                                                                │
│  ┌──────────┐  ┌─────────┐  ┌─────────┐  ┌────────────────┐  │
│  │  Image   │→ │ Persona │→ │ Design  │→ │    Staging     │  │
│  │ Analysis │  │  Agent  │  │  Agent  │  │  (Wan2.7 edit) │  │
│  └──────────┘  └─────────┘  └─────────┘  └───────┬────────┘  │
│                                                   │           │
│  ┌───────────┐  ┌─────────┐  ┌─────────┐          │           │
│  │ Publisher │← │  Video  │← │  Story  │←─────────┘           │
│  │   Agent   │  │   Gen   │  │  Agent  │                      │
│  └───────────┘  └────┬────┘  └────┬────┘                      │
│                      │            │                            │
│                [HappyHorse]  [Qwen TTS] → ffmpeg merge         │
│                                         → WebVTT subtitles     │
└────────────────────────────────────────────────────────────────┘
                            │
                            ▼
              ┌─────────────────────────────┐
              │         Qwen AI             │
              │  qwen3.7-max / qwen3.7-plus │
              │  wan2.7-image-pro           │
              │  happyhorse-1.1-i2v         │
              │  qwen3-tts-flash            │
              └─────────────────────────────┘
```

---

## Agent Pipeline

| Step | Agent | Role |
|---|---|---|
| 01 | **Image Understanding** | Analyses room type, size, lighting, furniture and style cues using Qwen Vision |
| 02 | **Persona** | Generates a target buyer persona matched to the room's style and condition |
| 03 | **Design** | Creates an interior design brief — style direction, colour palette, furniture list |
| 04 | **Staging** | Edits the room image via Wan2.7 image-to-image to realise the design brief |
| 05 | **Story** | Writes a 3-beat character-driven narration script — bans generic real-estate copy |
| 06 | **TTS** | Synthesises the story as a natural voiceover via Qwen TTS (Cherry voice) |
| 07 | **Video Gen** | Generates a 15-second 9:16 vertical video from the staged image via HappyHorse |
| 08 | **Publisher** | Produces a social caption, hashtags, and CTA from the story and persona |
| 09 | **Render** | Downloads all assets, merges video + audio + subtitles with ffmpeg |

Pipeline state machine: `queued → running (steps 1…9) → done / failed`

---

## API Usage by Agent

Each agent calls a specific Qwen API pattern. No agent is a black box — every external call is typed and auditable.

| Agent | Qwen LLM | Qwen Vision | DashScope Native |
|---|:---:|:---:|:---:|
| Image Understanding | — | ✅ `vision chat` | — |
| Persona | ✅ `chat` | — | — |
| Design | ✅ `chat` | — | — |
| Staging | — | — | ✅ `wan2.7 edit` |
| Story | ✅ `chat` | — | — |
| TTS | — | — | ✅ `qwen3-tts-flash` |
| Video Gen | — | — | ✅ `happyhorse i2v` |
| Publisher | ✅ `chat` | — | — |

### Qwen LLM — How It's Called

RoomReel uses Qwen's **OpenAI-compatible** endpoint for all text agents:

```rust
// llm.rs — shared across Persona, Design, Story, Publisher
pub async fn chat(&self, system: &str, user: &str) -> Result<String> {
    let body = json!({
        "model": &self.model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user",   "content": user   }
        ],
        "enable_thinking": false
    });
    // → POST https://dashscope-intl.aliyuncs.com/compatible-mode/v1/chat/completions
}
```

### DashScope Native — Image, Video, TTS

```rust
// dashscope.rs — async polling for image and video generation
pub async fn edit_image(&self, prompt: &str, image_b64: &str) -> Result<String> {
    // POST /api/v1/services/aigc/image2image/image-synthesis
    // polls until task completes → returns image URL
}

pub async fn generate_video(&self, prompt: &str, image_url: &str) -> Result<String> {
    // POST /api/v1/services/aigc/video-generation/video-synthesis
    // resolution: "1080x1920", duration: 15
    // polls until task completes → returns video URL
}

pub async fn synthesize_speech(&self, text: &str) -> Result<String> {
    // POST /api/v1/services/aigc/text-generation/generation  (sync)
    // → returns audio URL directly
}
```

---

## Problems We Solve

### 1. Content Production Is Manual and Fragmented

Producing a listing reel requires staging photos, hiring videographers, writing scripts, recording voiceovers, editing footage, and writing captions — across 5+ tools and hours of work.

With RoomReel: one photo triggers a fully automated pipeline. Each agent produces typed output consumed by the next stage — a **typed AI content pipeline**.

### 2. AI-Generated Copy Is Generic

Most AI tools produce the same "Spacious, light-filled room perfect for entertaining" copy. Buyers ignore it.

With RoomReel: the `StoryAgent` is explicitly prompted with a named character, sensory detail requirements, an emotional arc, and a ban on generic real-estate phrases — producing narration that feels like a short film, not a listing.

### 3. Listing Videos Require Professional Equipment

9:16 vertical reels require a cinematographer, gimbal, and editor. Small agencies cannot afford it per listing.

With RoomReel: the `VideoGenAgent` produces a cinematic 9:16 15-second video from a single staged image via HappyHorse image-to-video. No camera required.

### 4. No Visibility Into What the AI Produced

Most AI content tools return a result with no explanation.

With RoomReel: every agent's reasoning is stored in `output.json` and surfaced in the frontend reasoning trail — persona rationale, design decisions, story beats, and publisher logic are all visible and auditable.

---

## Implementation Highlights

### Qwen Multi-Agent Prompting

Each agent uses a domain-specific system prompt — not a single shared prompt:

```rust
// agents/story.rs — bans generic copy, requires named character and sensory detail
let system = "You are a cinematic real estate storyteller. \
    Rules: 1) Name your character. 2) Use sensory detail in every beat. \
    3) End with an emotional closing line. \
    4) NEVER use: spacious, light-filled, perfect for entertaining, \
       dream home, stunning, or any generic real-estate phrase.";

// agents/persona.rs — grounds persona in the actual room analysis
let user = format!(
    "Room: {} | Style cues: {:?} | Condition: {}\n\
     Generate a target buyer persona as JSON.",
    room.room_type, room.style_cues, room.condition
);
```

### Async Rust Pipeline with Progress Callbacks

The pipeline accepts a typed progress callback so the same `pipeline::run` function drives both the CLI and the REST API:

```rust
// pipeline.rs
pub async fn run<F>(image_path: &str, out_dir: &Path, progress: F)
    -> Result<(PipelineState, OutputPaths)>
where
    F: Fn(u8, u8, &str)  // (current_step, total_steps, message)
{
    progress(1, 9, "Analysing room...");
    let room = agents::image_understanding::run(&state).await?;
    progress(2, 9, "Building persona...");
    // ...
}
```

### Non-Blocking REST API with Job Store

Each pipeline run is spawned as a `tokio::spawn` task. The frontend polls at 2.5s intervals:

```rust
// server.rs — fires pipeline in background, client polls
async fn spawn_pipeline(jobs: JobStore, job_id: String, ...) {
    tokio::spawn(async move {
        pipeline::run(&image_path, &out_dir, |step, total, msg| {
            // updates shared JobStore via Arc<RwLock<HashMap>>
        }).await
    });
}
// GET /api/jobs/:id → returns current status, progress, and result files
```

---

## Why RoomReel Is Different

RoomReel treats **AI agents as stateful typed pipeline stages**, not one-shot chatbots:

- Each agent receives structured context (room analysis + previous agent outputs) and produces typed Rust structs consumed by the next stage — a **typed AI pipeline**
- The **StoryAgent** is a first-class creative primitive, not a template — it receives the full furniture list for grounding and is explicitly constrained to produce cinematic narration
- The **pipeline::run** function accepts a generic progress callback — the same code drives the CLI, the REST API, and future WebSocket streaming without modification
- The **frontend reasoning trail** surfaces every agent's full output, making the AI's decisions transparent and auditable — not a black box result
- All outputs are persisted to `output/{job_id}/` — every pipeline run is fully reproducible from `output.json`

---

## Project Structure

```
roomreel/
├── backend/                    # Rust API server + pipeline
│   ├── src/
│   │   ├── agents/
│   │   │   ├── image_understanding.rs  # Qwen Vision room analysis
│   │   │   ├── persona.rs              # Buyer persona generation
│   │   │   ├── design.rs               # Interior design brief
│   │   │   ├── staging.rs              # Wan2.7 image editing
│   │   │   ├── story.rs                # Character story script
│   │   │   ├── tts.rs                  # Qwen TTS voiceover
│   │   │   ├── video_gen.rs            # HappyHorse video generation
│   │   │   └── publisher.rs            # Social post generator
│   │   ├── pipeline.rs         # Orchestrator with progress callback
│   │   ├── server.rs           # Axum REST API + job store
│   │   ├── dashscope.rs        # DashScope native API client
│   │   ├── llm.rs              # Qwen OpenAI-compat client
│   │   ├── merger.rs           # ffmpeg video+audio merge
│   │   ├── subtitler.rs        # WebVTT subtitle generator
│   │   ├── downloader.rs       # Asset downloader
│   │   ├── config.rs           # Env var configuration
│   │   └── types.rs            # Shared structs
│   ├── Dockerfile              # linux/amd64 two-stage build
│   ├── viewer.html             # Standalone reasoning trail viewer
│   └── .env                    # API keys (not committed)
├── frontend/                   # React 18 + TypeScript + Vite
│   └── src/
│       ├── App.tsx             # Upload · progress · results
│       ├── App.css             # Dark premium theme
│       ├── api.ts              # REST client
│       └── types.ts            # TypeScript types mirroring Rust structs
└── README.md
```

---

## Local Development

```bash
# Backend API
cd backend
cp .env.example .env       # fill in API keys
cargo run -- serve         # http://localhost:3000

# Frontend
cd frontend
pnpm install
pnpm dev                   # http://localhost:5173

# CLI — run pipeline without the frontend
cd backend
cargo run                  # uses backend/room.jpg by default
cargo run -- /path/to/room.jpg
```

---

## Environment Variables

| Variable | Description |
|---|---|
| `QWEN_API_KEY` | Alibaba Cloud Model Studio API key |
| `QWEN_ENDPOINT` | Qwen chat completions URL |
| `QWEN_MODEL` | LLM model (e.g. `qwen3.7-max`) |
| `QWEN_VISION_MODEL` | Vision model (e.g. `qwen3.7-plus`) |
| `DASHSCOPE_BASE_URL` | DashScope native API base URL |
| `IMAGE_GEN_MODEL` | Image editing model (`wan2.7-image-pro`) |
| `IMAGE_TO_VIDEO_MODEL` | Video generation model (`happyhorse-1.1-i2v`) |
| `TTS_MODEL` | TTS model (`qwen3-tts-flash`) |
| `TTS_VOICE` | TTS voice name (`Cherry`) |
| `PORT` | Server port (default `3000`) |

---

## Deployment

```bash
# Build + push to Docker Hub
cd backend
docker buildx build --platform linux/amd64 \
  -t jfkongphop/roomreel-api:latest --push .

# Run on any server
docker run -d \
  --name roomreel \
  -p 3000:3000 \
  --env-file .env \
  -v /data/roomreel/output:/app/output \
  jfkongphop/roomreel-api:latest
```

Alibaba FC settings: Custom Container · Image `jfkongphop/roomreel-api:latest` · Startup `./backend serve` · Port `3000` · Timeout `300s`

---

## License

MIT © 2026 RoomReel

Built an autonomous AI real estate content pipeline in Rust + Qwen AI.

Drop a room photo → 8 AI agents handle everything:
analysis → staging → story → voice → video → social post

No camera. No editor. No copywriter. One API call.

#QwenAI #AlibabaCloud #AIAgents #Rust #RealEstate #Hackathon


> 🏁 **Submitted to: [Global AI Hackathon Series with Qwen Cloud](https://qwencloud-hackathon.devpost.com/) — Track 2: Content Creation**

RoomReel is a production-ready autonomous content generation system powered by **Qwen AI (Alibaba Cloud)**. Drop a room photo — a pipeline of specialised AI agents analyses the space, stages it, writes a character-driven story, synthesises a voiceover, generates a 9:16 vertical video, and produces a social post — end to end, without manual intervention.

[![License: MIT](https://img.shields.io/badge/License-MIT-purple.svg)](./LICENSE)
[![Powered by Qwen](https://img.shields.io/badge/Powered%20by-Qwen%20AI-orange)](https://dashscope-intl.aliyuncs.com)
[![Docker](https://img.shields.io/badge/Docker-jfkongphop%2Froomreel--api-blue)](https://hub.docker.com/r/jfkongphop/roomreel-api)

---

## Why RoomReel?

Real estate agents spend hours producing listing content across staging, photography, video editing, copywriting, and social media. RoomReel collapses the entire workflow into a single API call.

- Analyses room type, lighting, style, and furniture from a single photo
- Generates a target buyer persona and matching interior design brief
- Produces an AI-staged room image via Wan2.7 image editing
- Writes a character-driven story script — not generic real-estate copy
- Synthesises a natural voiceover with Qwen TTS
- Generates a 15-second 9:16 vertical video via HappyHorse image-to-video
- Merges video + voiceover + WebVTT subtitles with ffmpeg
- Outputs a ready-to-post caption + hashtags + CTA

---

## Screenshots

| | |
|---|---|
| **Upload** | Drag-and-drop room photo or paste URL |
| **Progress** | Live agent step tracker — 9 steps with animated status |
| **Before / After** | Side-by-side original vs AI-staged room |
| **Video Player** | 9:16 phone-frame video with subtitle track |
| **Reasoning Trail** | Full agent output — persona, design, storyboard, social post |

---

## Features

| Feature | Status |
|---------|--------|
| Multi-Agent Pipeline | ✅ |
| AI Room Staging | ✅ |
| Character Story Script | ✅ |
| Voice Synthesis (TTS) | ✅ |
| 15s 9:16 Video Generation | ✅ |
| Video + Audio Merge | ✅ |
| WebVTT Subtitles | ✅ |
| Social Post Generator | ✅ |
| REST API + Job Polling | ✅ |
| React Frontend | ✅ |
| Docker Deployment | ✅ |

---

## Qwen AI Services

| Service | Usage | Code Reference |
|---|---|---|
| **Qwen** (`qwen3.7-max`) | Persona, design, story, publisher agents | [`src/llm.rs`](./backend/src/llm.rs) |
| **Qwen Vision** (`qwen3.7-plus`) | Room analysis — type, lighting, furniture | [`src/agents/image_understanding.rs`](./backend/src/agents/image_understanding.rs) |
| **Wan2.7** (`wan2.7-image-pro`) | AI room staging — image editing | [`src/dashscope.rs`](./backend/src/dashscope.rs) |
| **HappyHorse** (`happyhorse-1.1-i2v`) | 15s 9:16 image-to-video generation | [`src/dashscope.rs`](./backend/src/dashscope.rs) |
| **Qwen TTS** (`qwen3-tts-flash`) | Voiceover synthesis from story script | [`src/dashscope.rs`](./backend/src/dashscope.rs) |

---

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     FRONTEND (React + Vite)                     │
│  Upload Zone (drag & drop / URL) → REST polling 2.5s            │
│  Progress Tracker · Before/After · VideoPlayer · ReasoningTrail │
└───────────────────────────┬─────────────────────────────────────┘
                            │ HTTP  (Vite proxy → :3000)
                            ▼
┌────────────────────────────────────────────────────────────────┐
│                  BACKEND — Rust / Axum                         │
│                                                                │
│  ┌──────────┐  ┌─────────┐  ┌─────────┐  ┌─────────────────┐  │
│  │  Image   │→ │ Persona │→ │ Design  │→ │    Staging      │  │
│  │ Analysis │  │  Agent  │  │  Agent  │  │  (Wan2.7 edit)  │  │
│  └──────────┘  └─────────┘  └─────────┘  └────────┬────────┘  │
│                                                    │           │
│  ┌──────────┐  ┌─────────┐  ┌─────────┐           │           │
│  │Publisher │← │  Video  │← │  Story  │←──────────┘           │
│  │  Agent   │  │   Gen   │  │  Agent  │                        │
│  └──────────┘  └────┬────┘  └────┬────┘                        │
│                     │            │                             │
│               ┌─────┘      ┌─────┘                            │
│               ▼            ▼                                   │
│          [HappyHorse]  [Qwen TTS]  →  ffmpeg merge             │
│                                    →  WebVTT subtitles         │
└────────────────────────────────────────────────────────────────┘
                            │
                            ▼
              ┌─────────────────────────┐
              │       Qwen AI           │
              │  qwen3.7-max / vision   │
              │  wan2.7 / happyhorse    │
              │  qwen3-tts-flash        │
              └─────────────────────────┘
```

---

## Agent Pipeline

| Step | Agent | Role |
|---|---|---|
| 01 | **Image Understanding** | Analyses room type, size, lighting, furniture, style cues using Qwen Vision |
| 02 | **Persona** | Generates target buyer persona matched to the room's style and condition |
| 03 | **Design** | Creates interior design brief — style, colour palette, furniture list |
| 04 | **Staging** | Edits the room image via Wan2.7 image-to-image to match the design brief |
| 05 | **Story** | Writes a 3-beat character-driven narration script — no generic real-estate copy |
| 06 | **TTS** | Synthesises the story as a natural voiceover via Qwen TTS (Cherry voice) |
| 07 | **Video Gen** | Generates a 15-second 9:16 vertical video from the staged image via HappyHorse |
| 08 | **Publisher** | Produces a social caption, hashtags, and CTA from the story and persona |
| 09 | **Render** | Downloads all assets, merges video + audio + subtitles with ffmpeg |

Pipeline state machine: `queued → running (step 1…9) → done / failed`

---

## API

| Method | Path | Description |
|---|---|---|
| `POST` | `/api/run` | Multipart image upload → `{"job_id":"..."}` |
| `POST` | `/api/run/url` | `{"image_url":"..."}` → `{"job_id":"..."}` |
| `GET` | `/api/jobs/:id` | Poll job status and results |
| `GET` | `/output/*` | Serve output files (video, audio, images, subtitles) |

### Poll Response

```json
{
  "job_id": "uuid",
  "status": "done",
  "progress": 9,
  "total": 9,
  "message": "Pipeline complete",
  "files": {
    "final_reel":  "/output/{id}/final_reel.mp4",
    "staged_room": "/output/{id}/staged_room.png",
    "voiceover":   "/output/{id}/voiceover.mp3",
    "subtitles":   "/output/{id}/subtitles.vtt",
    "output_json": "/output/{id}/output.json"
  }
}
```

---

## Project Structure

```
roomreel/
├── backend/                    # Rust API server + pipeline
│   ├── src/
│   │   ├── agents/
│   │   │   ├── image_understanding.rs  # Qwen Vision room analysis
│   │   │   ├── persona.rs              # Buyer persona generation
│   │   │   ├── design.rs               # Interior design brief
│   │   │   ├── staging.rs              # Wan2.7 image editing
│   │   │   ├── story.rs                # Character story script
│   │   │   ├── tts.rs                  # Qwen TTS voiceover
│   │   │   ├── video_gen.rs            # HappyHorse video generation
│   │   │   └── publisher.rs            # Social post generator
│   │   ├── pipeline.rs         # Orchestrator with progress callback
│   │   ├── server.rs           # Axum REST API + job store
│   │   ├── dashscope.rs        # DashScope native API client
│   │   ├── llm.rs              # Qwen OpenAI-compat client
│   │   ├── merger.rs           # ffmpeg video+audio merge
│   │   ├── subtitler.rs        # WebVTT subtitle generator
│   │   ├── downloader.rs       # Asset downloader
│   │   ├── config.rs           # Env var configuration
│   │   └── types.rs            # Shared structs
│   ├── Dockerfile              # linux/amd64 two-stage build
│   ├── viewer.html             # Standalone reasoning trail viewer
│   └── .env                    # API keys (not committed)
├── frontend/                   # React 18 + TypeScript + Vite
│   └── src/
│       ├── App.tsx             # Main UI — upload, progress, results
│       ├── App.css             # Dark premium theme
│       ├── api.ts              # REST client
│       └── types.ts            # TypeScript types mirroring Rust structs
└── README.md
```

---

## Local Development

```bash
# Backend API
cd backend
cp .env.example .env       # fill in API keys
cargo run -- serve         # http://localhost:3000

# Frontend
cd frontend
pnpm install
pnpm dev                   # http://localhost:5173

# CLI — run pipeline without the frontend
cd backend
cargo run                  # uses backend/room.jpg by default
cargo run -- /path/to/room.jpg
```

---

## Docker Deployment

```bash
# Pull and run
docker pull jfkongphop/roomreel-api:latest

docker run -d \
  --name roomreel \
  -p 3000:3000 \
  --env-file backend/.env \
  -v /data/roomreel/output:/app/output \
  jfkongphop/roomreel-api:latest

# Rebuild and push
cd backend
docker buildx build --platform linux/amd64 \
  -t jfkongphop/roomreel-api:latest --push .
```

**Alibaba Function Compute**: Custom Container · Image `jfkongphop/roomreel-api:latest` · Startup `./backend serve` · Port `3000` · Timeout `300s`

---

## Environment Variables

| Variable | Description |
|---|---|
| `QWEN_API_KEY` | Alibaba Cloud Model Studio API key |
| `QWEN_ENDPOINT` | Qwen chat completions URL |
| `QWEN_MODEL` | LLM model (e.g. `qwen3.7-max`) |
| `QWEN_VISION_MODEL` | Vision model (e.g. `qwen3.7-plus`) |
| `DASHSCOPE_BASE_URL` | DashScope native API base URL |
| `IMAGE_GEN_MODEL` | Image editing model (`wan2.7-image-pro`) |
| `IMAGE_TO_VIDEO_MODEL` | Video generation model (`happyhorse-1.1-i2v`) |
| `TTS_MODEL` | TTS model (`qwen3-tts-flash`) |
| `TTS_VOICE` | TTS voice name (`Cherry`) |
| `PORT` | Server port (default `3000`) |

---

## License

MIT © 2026 RoomReel

Drop a room photo → 8 AI agents stage it, write a story, synthesise a voice, and render a 15-second reel.

Zero manual steps. One API call. Ready to post.

🔗 `jfkongphop/roomreel-api` on Docker Hub

#QwenAI #AlibabaCloud #AIAgents #Rust #RealEstate #Hackathon
