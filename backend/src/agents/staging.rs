/// Step 5 — Scene Staging Agent
///
/// Keeps the original room structure (walls, floors, windows, lighting) exactly
/// as-is and edits only the furniture using wan2.7-image-pro's image-editing mode.
/// This is the "token efficiency" differentiator: edit, don't regenerate.
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use tracing::info;

use crate::dashscope::DashScopeClient;
use crate::types::{DesignOutput, PersonaOutput};

pub async fn stage_room(
  ds: &DashScopeClient,
  image_path: &str,
  design: &DesignOutput,
  persona: &PersonaOutput,
) -> Result<String> {
  info!("[Step 5] Scene Staging (image edit — keep structure, swap furniture)");

  // Build the image source: data-URI for local files, plain URL for remote
  let image_source = if image_path.starts_with("http://") || image_path.starts_with("https://") {
    image_path.to_string()
  } else {
    let bytes =
      std::fs::read(image_path).with_context(|| format!("Cannot read image: {}", image_path))?;
    let b64 = STANDARD.encode(&bytes);
    let mime = if image_path.ends_with(".png") {
      "image/png"
    } else {
      "image/jpeg"
    };
    format!("data:{};base64,{}", mime, b64)
  };

  // Edit instruction: preserve structure, replace furniture only
  let edit_prompt = format!(
    "Keep the room's walls, floors, windows, ceiling, and lighting exactly as they are. \
     Remove all existing furniture and replace it with: {}. \
     Apply a {} interior style with a colour palette of {}. \
     Target feel: {}. \
     Professional real-estate photography, wide angle, natural light, ultra-detailed.",
    design.furniture_needed.join(", "),
    design.style,
    design.palette.join(", "),
    persona.persona,
  );

  info!(
    "[Step 5] Edit prompt: {}",
    &edit_prompt[..edit_prompt.len().min(100)]
  );

  let image_url = ds
    .edit_image(&image_source, &edit_prompt)
    .await
    .context("Image editing failed")?;

  info!("[Step 5] Staged image: {}", image_url);
  Ok(image_url)
}
