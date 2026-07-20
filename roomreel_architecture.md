# RoomReel — Architecture Context

**One-liner:** RoomReel turns a single room photo into a personalized, story-driven video ad — staged, narrated, and ready to publish.

**Track:** Qwen Cloud Hackathon — Track 2: AI Showrunner
**Core value:** Multi-agent pipeline that reasons about *who* a room is for, stages it accordingly, tells a short story around it, and produces a publish-ready video — while minimizing token/generation cost via editing instead of full regeneration.

---

## Pipeline Overview

```
Room Photo
   │
   ▼
[1] Image Understanding Agent
   │  (room description: layout, light, furniture, style, condition)
   ▼
[2] Persona Agent
   │  (target lifestyle: e.g. young professional, family, creative, retiree)
   ▼
[3] Design Agent
   │  (staging plan: furniture style, palette, tone, layout suggestions)
   ▼
[4] Furniture Search Agent
   │  (specific furniture items matching the staging plan)
   ▼
[5] Scene Staging Agent (image/video edit)
   │  (staged room — furniture visually added)
   ▼
[6] Story Agent
   │  (short narrative script: character + emotional hook + beats)
   ▼
[7] Video Generation Agent
   │  (final video from staged scene + story)
   ▼
[8] Text-to-Speech Agent
   │  (voiceover matching persona tone)
   ▼
[9] Publisher Agent
   │  (final cut + caption/hashtags, ready to post)
   ▼
Published Reel
```

---

## Step-by-Step Detail

### Step 1 — Image Understanding
- **Input:** Room photo(s)
- **Model:** `qwen3.5-omni-plus` (multimodal image → text)
- **Output (structured):**
```json
{
  "room_type": "living room",
  "size": "medium",
  "lighting": "natural, south-facing",
  "existing_furniture": ["empty"],
  "style_cues": ["modern", "high ceiling", "wood flooring"],
  "condition": "empty"
}
```

### Step 2 — Persona Agent
- **Input:** Room description JSON (+ optional user override)
- **Model:** `qwen3.7-plus` (text reasoning)
- **Output:**
```json
{
  "persona": "young creative professional",
  "reasoning": "compact layout + large windows + urban view suggests a solo creative buyer"
}
```

### Step 3 — Design Agent
- **Input:** Persona + room description
- **Model:** `qwen3.7-plus`
- **Output:**
```json
{
  "style": "minimalist modern",
  "palette": ["warm white", "walnut wood", "sage green accents"],
  "furniture_needed": ["sofa", "coffee table", "bookshelf", "reading chair"],
  "reasoning": "empty corner near window suggested for reading nook"
}
```

### Step 4 — Furniture Search Agent
- **Input:** Design Agent output
- **Action:** Search furniture catalog/dataset for matching items
- **Output:** List of furniture references (image refs or descriptions) to insert

### Step 5 — Scene Staging (Image/Video Edit)
- **Input:** Original photo + furniture selections
- **Model:** `happyhorse-1.0-video-edit` (preferred — edits existing scene) or `wan2.7-image-pro` / `qwen-image-2.0-pro` for still staging first
- **Output:** Staged room image/video
- **Why it matters:** Editing instead of regenerating = token efficiency angle for judging criteria

### Step 6 — Story Agent
- **Input:** Persona + staged room description
- **Model:** `qwen3.7-plus`
- **Output:** Short script (3–5 beats) — character, hook, emotional arc tied to the room

### Step 7 — Video Generation
- **Input:** Staged scene + story script
- **Model:** `happyhorse-1.1-i2v` (image-to-video, keeps room consistent)
  - Optional: `happyhorse-1.1-t2v` for supplementary story shots not tied to original photo
- **Output:** Final video (visual only)

### Step 8 — Text-to-Speech
- **Input:** Story script + persona tone
- **Model:** *(TBD — confirm TTS model available in platform catalog)*
- **Output:** Voiceover audio matching persona (energetic / warm / calm etc.)

### Step 9 — Publisher Agent
- **Input:** Final video + voiceover + persona/story context
- **Action:** Assemble final cut, generate caption + hashtags matching platform tone (IG/TikTok), prepare for posting
- **Output:** Publish-ready reel + metadata

---

## POC Scope (build this first)

For a proof-of-concept, simplify to the critical path:

1. Upload one room photo
2. Step 1 (Image Understanding) → Step 2 (Persona) → Step 3 (Design) — chain these as one reasoning pass if needed to save time
3. Step 5 (Staging) — even a simple prompt-based edit is fine for POC
4. Step 6 (Story) — short script, 3 beats max
5. Step 7 (Video Gen) — single short clip (5–10 sec) is enough to prove the concept
6. Step 8 (TTS) — basic narration, one voice
7. Skip Step 4 (Furniture Search) and Step 9 (Publisher) for POC — mention as "future work" in your demo

**Goal for POC:** prove the reasoning chain works end-to-end (photo → persona → story → staged video → narration), even with rough visual quality. Polish comes after POC validates the pipeline.

---

## Key Differentiators to Highlight

- **Reasoning is visible:** each agent's output can be shown/logged, proving genuine multi-step reasoning (not just prompt chaining)
- **Token efficiency:** editing existing scenes (Step 5) instead of full regeneration
- **Personalization:** persona-driven staging + story, not a generic template
- **Full autonomy:** photo in → publish-ready reel out, no manual editing steps
