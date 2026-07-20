/// Agent 8 — Publisher
///
/// Generates a ready-to-post social media caption, hashtags, and call-to-action
/// from the story script and persona. No real posting — just content generation.
use anyhow::{Context, Result};
use tracing::info;

use crate::llm::LlmClient;
use crate::types::{PersonaOutput, PublisherOutput, StoryScript};
use crate::utils::extract_json;

const SYSTEM: &str = "You are a social media strategist specialising in real estate and lifestyle brands. \
    Write punchy, scroll-stopping captions for Instagram and TikTok. \
    Return structured JSON only — no markdown, no commentary.";

pub async fn generate_post(
  client: &LlmClient,
  story: &StoryScript,
  persona: &PersonaOutput,
) -> Result<PublisherOutput> {
  info!("[Agent 8] Publisher");

  let user = format!(
    "Write a social media post for a property reel with this story:\n\
     - Character: {}\n\
     - Hook: \"{}\"\n\
     - Emotional arc: {}\n\
     - Target audience: {}\n\n\
     Rules:\n\
     1. Caption: 2-3 punchy sentences. Start with the hook or a riff on it. Sound human, not corporate.\n\
     2. Hashtags: 8-12 relevant tags (mix of broad + niche real estate / lifestyle).\n\
     3. CTA: one short, specific call-to-action line (e.g. 'Link in bio to book a viewing.').\n\n\
     Return ONLY a JSON object:\n\
     {{\n\
       \"caption\":  \"the post caption\",\n\
       \"hashtags\": [\"#tag1\", \"#tag2\", \"...\"],\n\
       \"cta\":      \"call-to-action line\"\n\
     }}",
    story.character, story.hook, story.emotional_arc, persona.persona,
  );

  let raw = client.chat(SYSTEM, &user).await?;
  let json_str = extract_json(&raw);

  let post: PublisherOutput = serde_json::from_str(&json_str)
    .with_context(|| format!("Failed to parse PublisherOutput.\nRaw:\n{}", raw))?;

  info!(
    "[Agent 8] Caption: \"{}\"",
    &post.caption[..post.caption.len().min(60)]
  );
  Ok(post)
}
