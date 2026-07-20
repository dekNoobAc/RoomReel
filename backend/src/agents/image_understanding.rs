/// Step 1 — Image Understanding
///
/// Sends the room photo to a vision-language model and returns a structured
/// description of the space (type, size, lighting, style cues, condition).
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use tracing::info;

use crate::llm::LlmClient;
use crate::types::RoomDescription;
use crate::utils::extract_json;

const PROMPT: &str = r#"Analyse this room and return ONLY a JSON object with exactly these fields:
{
  "room_type":           "e.g. living room",
  "size":                "small | medium | large",
  "lighting":            "describe the lighting conditions",
  "existing_furniture":  ["list visible items, or the string \"empty\" if none"],
  "style_cues":          ["design/architecture observations"],
  "condition":           "empty | partially furnished | furnished"
}"#;

pub async fn analyze_room(client: &LlmClient, image_path: &str) -> Result<RoomDescription> {
  info!("[Step 1] Image Understanding — {}", image_path);

  // Build image source: data-URI for local files, plain URL otherwise
  let image_source = if image_path.starts_with("http://") || image_path.starts_with("https://") {
    image_path.to_string()
  } else {
    let bytes = std::fs::read(image_path)
      .with_context(|| format!("Cannot read image file: {}", image_path))?;
    let b64 = STANDARD.encode(&bytes);
    let mime = if image_path.ends_with(".png") {
      "image/png"
    } else {
      "image/jpeg"
    };
    format!("data:{};base64,{}", mime, b64)
  };

  let raw = client.chat_vision(PROMPT, &image_source).await?;
  let json_str = extract_json(&raw);

  let desc: RoomDescription = serde_json::from_str(&json_str)
    .with_context(|| format!("Failed to parse RoomDescription.\nRaw LLM output:\n{}", raw))?;

  info!(
    "[Step 1] Done — {} ({}) | style cues: {:?}",
    desc.room_type, desc.condition, desc.style_cues
  );
  Ok(desc)
}
