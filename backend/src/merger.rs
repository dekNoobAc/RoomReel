use anyhow::{Result, bail};
use std::path::Path;
use tokio::process::Command;
use tracing::{info, warn};

/// Merge video + voiceover into `output_path`.
///
/// Strategy A — video has audio:  music at 20% + voice at 150%, padded to video length.
/// Strategy B — no music track:   voice-only, padded to video length.
///
/// Requires ffmpeg: `brew install ffmpeg`
pub async fn merge(
  video_path: &Path,
  audio_path: &Path,
  output_path: &Path,
) -> Result<()> {
  let check = Command::new("ffmpeg").arg("-version").output().await;
  if check.is_err() {
    bail!("ffmpeg not found. Install with: brew install ffmpeg");
  }

  info!(
    "[Merge] {} + {} → {}",
    video_path.display(),
    audio_path.display(),
    output_path.display()
  );

  // ── Strategy A: mix video music (20%) + voiceover (150%) ────────────────
  let out_a = Command::new("ffmpeg")
    .args([
      "-y",
      "-i", video_path.to_str().unwrap_or_default(),
      "-i", audio_path.to_str().unwrap_or_default(),
      "-filter_complex",
      "[0:a]volume=0.2[bg];[1:a]volume=1.5,apad[vo];[bg][vo]amix=inputs=2:duration=first:normalize=0[a]",
      "-map", "0:v", "-map", "[a]",
      "-c:v", "copy", "-c:a", "aac", "-b:a", "192k",
      output_path.to_str().unwrap_or_default(),
    ])
    .output()
    .await?;

  if out_a.status.success() {
    info!("[Merge] ✓ music + voice");
    return Ok(());
  }
  let stderr_a = String::from_utf8_lossy(&out_a.stderr);
  warn!("[Merge] Strategy A failed → B\n{}", &stderr_a[..stderr_a.len().min(300)]);

  // ── Strategy B: voice-only ───────────────────────────────────────────────
  let out_b = Command::new("ffmpeg")
    .args([
      "-y",
      "-i", video_path.to_str().unwrap_or_default(),
      "-i", audio_path.to_str().unwrap_or_default(),
      "-map", "0:v", "-map", "1:a",
      "-c:v", "copy", "-c:a", "aac", "-b:a", "192k",
      "-af", "apad", "-shortest",
      output_path.to_str().unwrap_or_default(),
    ])
    .output()
    .await?;

  if out_b.status.success() {
    info!("[Merge] ✓ voice only");
    return Ok(());
  }

  let stderr_b = String::from_utf8_lossy(&out_b.stderr);
  bail!(
    "Merge failed.\nA: {}\nB: {}",
    &stderr_a[..stderr_a.len().min(400)],
    &stderr_b[..stderr_b.len().min(400)],
  );
}
