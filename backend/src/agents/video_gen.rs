/// Step 7 — Video Generation Agent
///
/// Converts the staged room image + story hook into a short (5 s) video clip
/// using the image-to-video model.  Returns the public URL of the video.
use anyhow::{Context, Result};
use tracing::info;

use crate::dashscope::DashScopeClient;
use crate::types::StoryScript;

pub async fn generate_video(
  ds: &DashScopeClient,
  staged_image_url: &str,
  story: &StoryScript,
) -> Result<String> {
  info!("[Step 7] Video Generation");

  // Build a cinematic motion prompt from the story's first beat
  let motion_prompt = story
    .beats
    .first()
    .map(|b| {
      format!(
        "Slow cinematic pan through a beautifully staged room. {}  \
                 Warm natural light, dust motes, ultra-realistic.",
        b.description
      )
    })
    .unwrap_or_else(|| {
      "Slow cinematic pan through a beautifully staged room, \
             warm natural light, ultra-realistic."
        .to_string()
    });

  info!(
    "[Step 7] Motion prompt: {}",
    &motion_prompt[..motion_prompt.len().min(80)]
  );

  let video_url = ds
    .generate_video(staged_image_url, &motion_prompt)
    .await
    .context("Video generation failed")?;

  info!("[Step 7] Video: {}", video_url);
  Ok(video_url)
}
