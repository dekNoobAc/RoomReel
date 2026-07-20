/// Step 8 — Text-to-Speech Agent
///
/// Concatenates the narration lines from all story beats, picks a voice that
/// matches the persona tone, and synthesises the voiceover via CosyVoice.
/// Returns the public URL of the audio file.
use anyhow::{Context, Result};
use tracing::info;

use crate::config::Config;
use crate::dashscope::DashScopeClient;
use crate::types::{PersonaOutput, StoryScript};

/// Maps a persona label to a qwen3-tts-flash voice ID.
/// Voice list: https://docs.qwencloud.com/api-reference/speech-synthesis/qwen-tts/voice-list
fn pick_voice(persona: &str, default_voice: &str) -> String {
  let p = persona.to_lowercase();
  if p.contains("young") || p.contains("creative") || p.contains("professional") {
    "Cherry".to_string() // Energetic, modern English female
  } else if p.contains("family") || p.contains("parent") {
    "Ethan".to_string() // Warm English male
  } else if p.contains("retir") || p.contains("senior") {
    "Serena".to_string() // Calm, measured English female
  } else {
    default_voice.to_string()
  }
}

pub async fn generate_voiceover(
  ds: &DashScopeClient,
  config: &Config,
  story: &StoryScript,
  persona: &PersonaOutput,
) -> Result<String> {
  info!("[Step 8] Text-to-Speech");

  // Build full narration: hook + beat narration lines
  let narration = std::iter::once(story.hook.as_str())
    .chain(story.beats.iter().map(|b| b.narration.as_str()))
    .collect::<Vec<_>>()
    .join("  ");

  info!(
    "[Step 8] Narration ({} chars): {}",
    narration.len(),
    &narration[..narration.len().min(60)]
  );

  let voice = pick_voice(&persona.persona, &config.tts_voice);
  info!("[Step 8] Voice: {}", voice);

  let audio_url = ds
    .synthesize_speech(&narration, &voice)
    .await
    .context("TTS synthesis failed")?;

  info!("[Step 8] Audio: {}", audio_url);
  Ok(audio_url)
}
