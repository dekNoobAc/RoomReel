/// Step 2 — Persona Agent
///
/// Infers the ideal target lifestyle/buyer for the property based on the
/// room description, and returns a short persona label with reasoning.
use anyhow::{Context, Result};
use tracing::info;

use crate::llm::LlmClient;
use crate::types::{PersonaOutput, RoomDescription};
use crate::utils::extract_json;

const SYSTEM: &str = "You are a real-estate marketing strategist. \
    Given a room description you identify the most compelling target persona \
    and return structured JSON only.";

pub async fn identify_persona(client: &LlmClient, room: &RoomDescription) -> Result<PersonaOutput> {
  info!("[Step 2] Persona Agent");

  let room_json = serde_json::to_string_pretty(room)?;
  let user = format!(
    "Room description:\n{}\n\n\
         Return ONLY a JSON object:\n\
         {{\n\
           \"persona\":   \"concise label, e.g. 'young creative professional'\",\n\
           \"reasoning\": \"2-3 sentences explaining why\"\n\
         }}",
    room_json
  );

  let raw = client.chat(SYSTEM, &user).await?;
  let json_str = extract_json(&raw);

  let persona: PersonaOutput = serde_json::from_str(&json_str)
    .with_context(|| format!("Failed to parse PersonaOutput.\nRaw:\n{}", raw))?;

  info!("[Step 2] Persona: {}", persona.persona);
  Ok(persona)
}
