/// Subtitler — generates a WebVTT subtitle file from story beats.
///
/// The WebVTT file is saved alongside final_reel.mp4 and referenced by the
/// HTML5 <track> element in viewer.html so subtitles appear in the browser player.
/// Each beat is timed evenly across the video duration (default 15 s).
use anyhow::Result;
use std::path::Path;
use tracing::info;

use crate::types::StoryBeat;

/// Write a WebVTT file from `beats` timed across `total_secs` seconds.
/// Output is written to `output_path` (e.g. `output/final_reel.vtt`).
pub fn write_vtt(beats: &[StoryBeat], total_secs: f32, output_path: &Path) -> Result<()> {
  let beat_dur = total_secs / beats.len().max(1) as f32;
  let mut vtt = String::from("WEBVTT\n\n");

  for (i, beat) in beats.iter().enumerate() {
    let t0 = i as f32 * beat_dur;
    let t1 = t0 + beat_dur;
    let start = format_vtt_time(t0);
    let end = format_vtt_time(t1);
    vtt.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, start, end, beat.narration));
  }

  std::fs::write(output_path, &vtt)?;
  info!("[Subtitler] Written → {}", output_path.display());
  Ok(())
}

/// Format seconds as `HH:MM:SS.mmm` (WebVTT timestamp format).
fn format_vtt_time(secs: f32) -> String {
  let total_ms = (secs * 1000.0) as u32;
  let ms = total_ms % 1000;
  let s = (total_ms / 1000) % 60;
  let m = (total_ms / 60_000) % 60;
  let h = total_ms / 3_600_000;
  format!("{:02}:{:02}:{:02}.{:03}", h, m, s, ms)
}
