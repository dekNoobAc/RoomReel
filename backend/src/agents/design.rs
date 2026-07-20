/// Step 3 — Design Agent
///
/// Creates a staging plan (style, colour palette, furniture list) tailored to
/// both the room's characteristics and the identified persona.
use anyhow::{Context, Result};
use tracing::info;

use crate::llm::LlmClient;
use crate::types::{DesignOutput, PersonaOutput, RoomDescription};
use crate::utils::extract_json;

const SYSTEM: &str = "You are an award-winning interior designer specialising in \
    real-estate staging for social media. Given a room description and target persona \
    you produce a precise, evocative staging plan. Return structured JSON only.";

pub async fn create_design_plan(
  client: &LlmClient,
  room: &RoomDescription,
  persona: &PersonaOutput,
) -> Result<DesignOutput> {
  info!("[Step 3] Design Agent");

  let room_json = serde_json::to_string_pretty(room)?;
  let user = format!(
    "Room description:\n{}\n\nTarget persona: {}\nReasoning: {}\n\n\
         Return ONLY a JSON object:\n\
         {{\n\
           \"style\":            \"interior design style label\",\n\
           \"palette\":          [\"colour 1\", \"colour 2\", \"colour 3\"],\n\
           \"furniture_needed\": [\"item 1\", \"item 2\", \"...\"],\n\
           \"reasoning\":        \"2-3 sentences on key staging decisions\"\n\
         }}",
    room_json, persona.persona, persona.reasoning
  );

  let raw = client.chat(SYSTEM, &user).await?;
  let json_str = extract_json(&raw);

  let design: DesignOutput = serde_json::from_str(&json_str)
    .with_context(|| format!("Failed to parse DesignOutput.\nRaw:\n{}", raw))?;

  info!(
    "[Step 3] Style: {} | furniture: {:?}",
    design.style, design.furniture_needed
  );
  Ok(design)
}
