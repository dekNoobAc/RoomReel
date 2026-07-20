/// Step 6 — Story Agent
///
/// Writes a short (3-beat) narrative script for the property reel: a character
/// sketch, an emotional hook, scene beats with narration lines, and an
/// emotional arc summary.
use anyhow::{Context, Result};
use tracing::info;

use crate::llm::LlmClient;
use crate::types::{DesignOutput, PersonaOutput, StoryScript};
use crate::utils::extract_json;

const SYSTEM: &str = "You are an award-winning short-film director writing emotional \
    property reels for Instagram and TikTok. \
    Your stories feel like micro-films, not listings: they have a real named character \
    (give them a first name), one honest human desire, and at least one small sensory \
    detail that makes the space feel lived-in (a coffee mug, morning light on the floor, \
    the smell of fresh paint). \
    Beat 1 = tension or longing. Beat 2 = discovery/possibility. Beat 3 = emotional resolution — \
    a closing line that lands in the chest, not just the eyes. \
    Never use generic real-estate phrases like 'beautiful home', 'perfect lifestyle', \
    'dream space', or 'welcome to'. \
    Return structured JSON only — no markdown, no commentary.";

pub async fn write_story(
  client: &LlmClient,
  persona: &PersonaOutput,
  design: &DesignOutput,
) -> Result<StoryScript> {
  info!("[Step 6] Story Agent");

  let user = format!(
    "Write a 3-beat property micro-story for this scenario:\n\
         - Target persona: {}\n\
         - Interior style: {}\n\
         - Colour palette: {}\n\
         - Key furniture: {}\n\n\
         Rules:\n\
         1. Give the character a real first name.\n\
         2. Beat 1 must open with tension or longing — something the character needs or has been missing.\n\
         3. Include one specific sensory detail tied to the room (light, texture, smell, sound).\n\
         4. Beat 3 narration must be an emotional closing line, not a description.\n\
         5. Hook must be under 12 words and make someone stop scrolling.\n\n\
         Return ONLY a JSON object:\n\
         {{\n\
           \"character\":    \"one sentence: name + who they are + what they want\",\n\
           \"hook\":         \"scroll-stopping opening line (max 12 words)\",\n\
           \"beats\": [\n\
             {{\"beat\": 1, \"description\": \"what the camera sees\", \"narration\": \"voiceover — tension or longing\"}},\n\
             {{\"beat\": 2, \"description\": \"what the camera sees\", \"narration\": \"voiceover — discovery or possibility\"}},\n\
             {{\"beat\": 3, \"description\": \"what the camera sees\", \"narration\": \"voiceover — emotional closing line\"}}\n\
           ],\n\
           \"emotional_arc\": \"one sentence: the internal journey from beat 1 to beat 3\"\n\
         }}",
    persona.persona,
    design.style,
    design.palette.join(", "),
    design.furniture_needed.join(", "),
  );

  let raw = client.chat(SYSTEM, &user).await?;
  let json_str = extract_json(&raw);

  let story: StoryScript = serde_json::from_str(&json_str)
    .with_context(|| format!("Failed to parse StoryScript.\nRaw:\n{}", raw))?;

  info!("[Step 6] Hook: \"{}\"", story.hook);
  Ok(story)
}
