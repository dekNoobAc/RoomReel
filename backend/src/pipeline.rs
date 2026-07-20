/// Pipeline runner — extracted from main.rs so both CLI and HTTP server can use it.
///
/// `run()` executes all 8 agents, downloads outputs, merges video+audio,
/// generates WebVTT, and reports progress via a callback.
use anyhow::Result;
use std::path::{Path, PathBuf};

use crate::{
  agents, config::Config, dashscope::DashScopeClient, downloader, llm::LlmClient, merger,
  subtitler, types::PipelineState,
};

/// Paths to all local output files produced by a pipeline run.
#[derive(Debug, Clone)]
pub struct OutputPaths {
  pub staged_room: PathBuf,
  pub video: PathBuf,
  pub voiceover: PathBuf,
  pub final_reel: PathBuf,
  pub subtitles: PathBuf,
  pub state_json: PathBuf,
}

/// Run the full pipeline.
///
/// `image_path` — local file path or https:// URL.
/// `out_dir`    — directory where all output files are written.
/// `progress`   — callback invoked at each step: `(step_num, total, message)`.
pub async fn run<F>(image_path: &str, out_dir: &Path, progress: F) -> Result<(PipelineState, OutputPaths)>
where
  F: Fn(u8, u8, &str),
{
  dotenv::dotenv().ok();
  let config = Config::from_env()?;
  let llm = LlmClient::new(config.clone());
  let ds = DashScopeClient::new(config.clone());
  let http = reqwest::Client::new();

  tokio::fs::create_dir_all(out_dir).await?;

  let mut state = PipelineState {
    image_path: image_path.to_string(),
    ..Default::default()
  };

  const TOTAL: u8 = 8;

  // ── 1: Image Understanding ─────────────────────────────────────────────
  progress(1, TOTAL, "Image Understanding — analysing room…");
  let room = agents::image_understanding::analyze_room(&llm, image_path).await?;
  state.room_description = Some(room.clone());

  // ── 2: Persona ────────────────────────────────────────────────────────
  progress(2, TOTAL, "Persona Agent — identifying target buyer…");
  let persona = agents::persona::identify_persona(&llm, &room).await?;
  state.persona = Some(persona.clone());

  // ── 3: Design ─────────────────────────────────────────────────────────
  progress(3, TOTAL, "Design Agent — creating staging plan…");
  let design = agents::design::create_design_plan(&llm, &room, &persona).await?;
  state.design = Some(design.clone());

  // ── 4: Scene Staging ──────────────────────────────────────────────────
  progress(4, TOTAL, "Scene Staging — editing room image (keeping structure)…");
  let staged_url = agents::staging::stage_room(&ds, image_path, &design, &persona).await?;
  state.staged_image_url = Some(staged_url.clone());

  // ── 5: Story ──────────────────────────────────────────────────────────
  progress(5, TOTAL, "Story Agent — writing 3-beat narrative…");
  let story = agents::story::write_story(&llm, &persona, &design).await?;
  state.story = Some(story.clone());

  // ── 6: Video Generation ───────────────────────────────────────────────
  progress(6, TOTAL, "Video Generation — rendering 15 s cinematic clip…");
  let video_url = agents::video_gen::generate_video(&ds, &staged_url, &story).await?;
  state.video_url = Some(video_url.clone());

  // ── 7: Text-to-Speech ─────────────────────────────────────────────────
  progress(7, TOTAL, "Text-to-Speech — synthesising voiceover…");
  let audio_url = agents::tts::generate_voiceover(&ds, &config, &story, &persona).await?;
  state.audio_url = Some(audio_url.clone());

  // ── 8: Publisher ──────────────────────────────────────────────────────
  progress(8, TOTAL, "Publisher Agent — writing social caption…");
  let post = agents::publisher::generate_post(&llm, &story, &persona).await?;
  state.publisher = Some(post);

  // ── Download ──────────────────────────────────────────────────────────
  let img_ext = downloader::ext_from_url(&staged_url, "jpg");
  let vid_ext = downloader::ext_from_url(&video_url, "mp4");
  let aud_ext = downloader::ext_from_url(&audio_url, "wav");

  let img_path = downloader::download(&http, &staged_url, out_dir, &format!("staged_room.{img_ext}")).await?;
  let vid_path = downloader::download(&http, &video_url,  out_dir, &format!("reel.{vid_ext}")).await?;
  let aud_path = downloader::download(&http, &audio_url,  out_dir, &format!("voiceover.{aud_ext}")).await?;

  // ── Merge video + audio ───────────────────────────────────────────────
  let final_path = out_dir.join("final_reel.mp4");
  merger::merge(&vid_path, &aud_path, &final_path).await.ok(); // non-fatal

  // ── WebVTT subtitles ──────────────────────────────────────────────────
  let vtt_path = out_dir.join("final_reel.vtt");
  subtitler::write_vtt(&story.beats, 15.0, &vtt_path).ok(); // non-fatal

  // ── Persist state.json ────────────────────────────────────────────────
  let state_path = out_dir.join("output.json");
  let json = serde_json::to_string_pretty(&state)?;
  std::fs::write(&state_path, &json)?;

  let paths = OutputPaths {
    staged_room: img_path,
    video: vid_path,
    voiceover: aud_path,
    final_reel: final_path,
    subtitles: vtt_path,
    state_json: state_path,
  };

  Ok((state, paths))
}
