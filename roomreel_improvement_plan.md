# RoomReel — Improvement Plan for Maximum Win Potential

**Current state:** Working end-to-end Rust pipeline (8 agents, real API integration, structured state, merged final video). This is already ahead of a typical hackathon POC. This doc outlines what to add/polish to move from "working" to "memorable."

**Track:** Qwen Cloud Hackathon — Track 2: AI Showrunner
**Judging criteria (inferred from track description):** narrative ability, multimodal orchestration, output quality under limited token budget

---

## 1. Make the Reasoning Visible (Highest ROI, Low Effort)

You already capture everything in `PipelineState` / `output.json`. The problem is judges won't see it unless you surface it.

**Build:** A single static HTML page (or even a Markdown-rendered slide) that reads `output.json` and displays the pipeline as a visual trail:

```
📷 Room Photo
   ↓
🔍 "Empty living room, natural light, modern style" (Image Understanding)
   ↓
👤 "Young creative professional" — reasoning: compact layout + large windows (Persona)
   ↓
🎨 Minimalist modern · warm white / walnut / sage · sofa + reading chair + bookshelf (Design)
   ↓
✏️ Staged image (before/after side-by-side)
   ↓
📖 "Maya just signed the lease..." — 3 beats, emotional arc (Story)
   ↓
🎬 Final 15s reel + voiceover (Cherry — energetic)
```

**Why this matters:** it's the single cheapest thing you can do to prove this is a *reasoning* system and not a black-box wrapper around a video API. Judges scan dozens of projects — a visual reasoning trail is what makes yours legible in 30 seconds.

**Effort:** ~1-2 hours (simple HTML/JS reading your existing JSON, or even a manually formatted markdown/slide if time is tight).

---

## 2. Prove Personalization Is Real, Not Hardcoded

**Build:** Run the *same* room photo through the pipeline twice with two different personas (either two different real rooms, or force-override the persona for a second run of the same room).

**Show side-by-side:**
| | Run A | Run B |
|---|---|---|
| Persona | Young creative professional | Family with kids |
| Design | Minimalist, sage/walnut | Warm tones, play area, safety layout |
| Story | "Maya just signed the lease..." | "The Chen family walks in for the first time..." |
| Voice | Cherry (energetic) | Ethan (warm) |

This single side-by-side comparison is worth more than any amount of verbal claiming — it's visual proof the system generalizes and reasons per-input rather than following a template.

**Effort:** Just 2 pipeline runs + a comparison slide. You already have the code to do this.

---

## 3. Make the Token-Efficiency Story Concrete

Your Scene Staging agent already keeps structure and only swaps furniture — that's a real efficiency win. Make it explicit and quantified:

- **Before/after comparison:** "Naive approach: regenerate full scene per shot (~3-4 full video-gen calls). RoomReel: 1 image-edit call + 1 image-to-video call — structure preserved, no redundant generation."
- If you can get even rough numbers (API calls made, or relative cost/token estimate), put them on a slide. A specific number beats a vague claim every time.
- Emphasize in your pitch script: *"We don't regenerate the room from scratch — we edit it. That's both cheaper and more visually consistent."*

**Effort:** Almost none — this is framing/counting what you already built, not new code.

---

## 4. Strengthen the "Drama" / Narrative Angle

This is your biggest scoring risk. A 15s real-estate reel can read as "ad" rather than "drama" unless the story has a genuine hook.

**Check your Story Agent's output for:**
- A real emotional hook in beat 1 (a question, tension, or specific human moment — not just "welcome to this beautiful home")
- A clear arc across the 3 beats (setup → discovery → resolution/feeling), not three disconnected descriptions
- Specificity — "Maya" not "the buyer"; a small concrete detail (a coffee mug, morning light) rather than generic real-estate language

**If your current prompts default toward generic ad copy**, tighten the Story Agent's system prompt to explicitly require:
1. A named character
2. One sentence of internal feeling/desire
3. A small sensory detail tied to the room
4. A closing line that lands emotionally, not just descriptively

**Effort:** Prompt engineering only — no new code, just iterate on `story.rs`'s prompt until outputs consistently feel like a story, not a listing description.

---

## 5. Demo Reliability — Have a Fallback

Live API calls (image edit, video gen, TTS) can fail or run slow during a live demo. Given you have async polling with retries already:

- **Pre-generate 1-2 polished example runs** ahead of time (different rooms/personas) as your primary demo material
- If doing live generation, have the pre-generated version ready as backup ("here's one we ran earlier in case the API is slow right now")
- Test your full pipeline at the actual venue Wi-Fi/network conditions if possible — DashScope async polling could be slower under load

**Effort:** No code changes — just discipline in demo prep.

---

## 6. Polish Additions (If Time Allows, in Priority Order)

1. **Before/after slide of staged room** (image only, no video needed) — cheap, visually strong
2. **Voice distinctness check** — confirm the persona-keyword matching in `tts.rs` doesn't silently default; test a few different persona phrasings to make sure Cherry/Ethan/Serena actually trigger correctly
3. **Publisher Agent stub** — even a simple function that generates a caption + hashtags from `StoryScript` (no real posting needed) rounds out the "full autonomy" pitch without needing real social media API integration
4. **Simple web UI instead of CLI** — if you have spare time, a minimal upload-photo → see-pipeline-run → watch-result web page is much more demo-friendly than a terminal. Not required, but elevates presentation quality a lot.

---

## 7. Pitch Script Structure (~60-90 seconds)

1. **Hook (10s):** "Empty rooms don't sell homes — stories do. RoomReel turns one photo into a personalized video ad in under a minute."
2. **Problem (10s):** Real estate listings are generic, staging is expensive and slow, and video ads today aren't personalized to the buyer.
3. **Live/pre-recorded demo (30-40s):** Show the reasoning trail from #1 → staged image → final video with voiceover. Narrate each agent's role as it appears.
4. **Differentiators (15s):** "Unlike a single-prompt video generator, RoomReel reasons in stages — persona, design, story — and edits the existing room instead of regenerating it, which keeps costs low and consistency high."
5. **Close (10s):** Show the side-by-side persona comparison (#2) as your final "wow" — proves it's not hardcoded.

---

## Priority Order Summary (if time is limited)

| Priority | Item | Effort | Impact |
|---|---|---|---|
| 1 | Reasoning trail visualization (#1) | Low | High |
| 2 | Persona side-by-side comparison (#2) | Low | High |
| 3 | Story Agent prompt tightening (#4) | Low | High |
| 4 | Token-efficiency framing (#3) | Very low | Medium-High |
| 5 | Demo fallback prep (#5) | Low | Medium-High (risk mitigation) |
| 6 | Publisher stub / simple UI (#6) | Medium | Medium |

**Bottom line:** Your codebase is already the hard part done well. What separates a strong-but-forgettable submission from a winning one at this point is almost entirely about **making the reasoning and personalization visible**, **tightening the story quality**, and **presenting it with a clean, reliable demo** — not more agents or more features.
