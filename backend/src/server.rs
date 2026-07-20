/// HTTP API server built with axum.
///
/// Routes:
///   POST /api/run              — upload image (multipart) or pass image_url (JSON) → { job_id }
///   GET  /api/jobs/:id         — poll job status / results
///   GET  /output/:job_id/*file — serve generated files
///   GET  /                     — serve viewer.html
use std::{
  collections::HashMap,
  path::PathBuf,
  sync::Arc,
};

use anyhow::Result;
use axum::{
  Json,
  Router,
  extract::{Multipart, Path, State},
  http::StatusCode,
  response::{Html, IntoResponse},
  routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tower_http::{cors::CorsLayer, services::ServeDir};
use tracing::info;
use uuid::Uuid;

use crate::pipeline;
use crate::types::PipelineState;

// ── Job state ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
  Queued,
  Running,
  Done,
  Failed,
}

#[derive(Debug, Clone, Serialize)]
pub struct Job {
  pub id: String,
  pub status: JobStatus,
  pub message: String,
  pub progress: u8,
  pub total: u8,
  pub result: Option<PipelineState>,
  pub files: Option<OutputFiles>,
  pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OutputFiles {
  pub staged_room: String,
  pub video: String,
  pub voiceover: String,
  pub final_reel: String,
  pub subtitles: String,
  pub output_json: String,
}

pub type JobStore = Arc<RwLock<HashMap<String, Job>>>;

// ── Request / response types ────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct RunByUrlRequest {
  pub image_url: String,
}

#[derive(Serialize)]
struct RunResponse {
  job_id: String,
}

// ── App state ────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AppState {
  pub jobs: JobStore,
}

// ── Router ───────────────────────────────────────────────────────────────────

pub fn router() -> Router {
  let state = AppState {
    jobs: Arc::new(RwLock::new(HashMap::new())),
  };

  Router::new()
    .route("/",             get(viewer_handler))
    .route("/api/run",      post(run_handler))
    .route("/api/run/url",  post(run_url_handler))
    .route("/api/jobs/:id", get(job_handler))
    .nest_service("/output", ServeDir::new("output"))
    .nest_service("/static", ServeDir::new("."))       // serves viewer.html, room.jpg, etc.
    .layer(CorsLayer::permissive())
    .with_state(state)
}

// ── Handlers ─────────────────────────────────────────────────────────────────

/// Serve viewer.html at root.
async fn viewer_handler() -> impl IntoResponse {
  match std::fs::read_to_string("viewer.html") {
    Ok(html) => Html(html).into_response(),
    Err(_) => (StatusCode::NOT_FOUND, "viewer.html not found").into_response(),
  }
}

/// POST /api/run — multipart image upload.
async fn run_handler(
  State(state): State<AppState>,
  mut multipart: Multipart,
) -> Result<impl IntoResponse, (StatusCode, String)> {
  let job_id = Uuid::new_v4().to_string();
  let out_dir = PathBuf::from("output").join(&job_id);

  // Extract `image` field from multipart
  let mut image_bytes: Option<Vec<u8>> = None;
  let mut image_ext = "jpg".to_string();

  while let Some(field) = multipart.next_field().await.map_err(|e| {
    (StatusCode::BAD_REQUEST, format!("Multipart error: {e}"))
  })? {
    if field.name() == Some("image") {
      let filename = field.file_name().unwrap_or("image.jpg").to_string();
      image_ext = filename.rsplit('.').next().unwrap_or("jpg").to_string();
      image_bytes = Some(field.bytes().await.map_err(|e| {
        (StatusCode::BAD_REQUEST, format!("Read error: {e}"))
      })?.to_vec());
    }
  }

  let bytes = image_bytes.ok_or((StatusCode::BAD_REQUEST, "No `image` field in form".to_string()))?;

  // Validate: must be jpeg or png
  let ext = image_ext.to_lowercase();
  if ext != "jpg" && ext != "jpeg" && ext != "png" {
    return Err((StatusCode::BAD_REQUEST, "Only jpg/png images are accepted".to_string()));
  }

  // Save uploaded image to job directory
  std::fs::create_dir_all(&out_dir).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
  let image_path = out_dir.join(format!("input.{ext}"));
  std::fs::write(&image_path, &bytes).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

  spawn_pipeline(state.jobs.clone(), job_id.clone(), image_path.to_string_lossy().to_string(), out_dir).await;

  Ok((StatusCode::ACCEPTED, Json(RunResponse { job_id })))
}

/// POST /api/run/url — JSON body { "image_url": "https://..." }.
async fn run_url_handler(
  State(state): State<AppState>,
  Json(req): Json<RunByUrlRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
  // Basic URL validation
  if !req.image_url.starts_with("http://") && !req.image_url.starts_with("https://") {
    return Err((StatusCode::BAD_REQUEST, "image_url must start with http:// or https://".to_string()));
  }

  let job_id = Uuid::new_v4().to_string();
  let out_dir = PathBuf::from("output").join(&job_id);
  std::fs::create_dir_all(&out_dir).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

  spawn_pipeline(state.jobs.clone(), job_id.clone(), req.image_url, out_dir).await;

  Ok((StatusCode::ACCEPTED, Json(RunResponse { job_id })))
}

/// GET /api/jobs/:id — poll status.
async fn job_handler(
  State(state): State<AppState>,
  Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
  let store = state.jobs.read().await;
  match store.get(&id) {
    Some(job) => Ok(Json(job.clone())),
    None => Err((StatusCode::NOT_FOUND, format!("Job {id} not found"))),
  }
}

// ── Pipeline task spawner ────────────────────────────────────────────────────

async fn spawn_pipeline(jobs: JobStore, job_id: String, image_path: String, out_dir: PathBuf) {
  // Insert initial queued state
  {
    let mut store = jobs.write().await;
    store.insert(job_id.clone(), Job {
      id: job_id.clone(),
      status: JobStatus::Queued,
      message: "Queued…".to_string(),
      progress: 0,
      total: 8,
      result: None,
      files: None,
      error: None,
    });
  }

  let jobs_clone = jobs.clone();
  let job_id_clone = job_id.clone();

  tokio::spawn(async move {
    info!("[Job {}] Starting pipeline for {}", job_id_clone, image_path);

    // Mark as running
    {
      let mut store = jobs_clone.write().await;
      if let Some(j) = store.get_mut(&job_id_clone) {
        j.status = JobStatus::Running;
        j.message = "Starting…".to_string();
      }
    }

    let jobs_progress = jobs_clone.clone();
    let id_progress = job_id_clone.clone();

    let result = pipeline::run(
      &image_path,
      &out_dir,
      move |step, total, msg| {
        // Update progress synchronously (best-effort; ignore lock contention)
        let jobs_inner = jobs_progress.clone();
        let id_inner = id_progress.clone();
        let msg = msg.to_string();
        tokio::spawn(async move {
          let mut store = jobs_inner.write().await;
          if let Some(j) = store.get_mut(&id_inner) {
            j.progress = step;
            j.total = total;
            j.message = msg;
            j.status = JobStatus::Running;
          }
        });
      },
    ).await;

    let mut store = jobs_clone.write().await;
    if let Some(j) = store.get_mut(&job_id_clone) {
      match result {
        Ok((state, paths)) => {
          let base = format!("/output/{job_id_clone}");
          j.status = JobStatus::Done;
          j.progress = 8;
          j.message = "Pipeline complete".to_string();
          j.files = Some(OutputFiles {
            staged_room: format!("{base}/{}", paths.staged_room.file_name().unwrap_or_default().to_string_lossy()),
            video:       format!("{base}/{}", paths.video.file_name().unwrap_or_default().to_string_lossy()),
            voiceover:   format!("{base}/{}", paths.voiceover.file_name().unwrap_or_default().to_string_lossy()),
            final_reel:  format!("{base}/{}", paths.final_reel.file_name().unwrap_or_default().to_string_lossy()),
            subtitles:   format!("{base}/{}", paths.subtitles.file_name().unwrap_or_default().to_string_lossy()),
            output_json: format!("{base}/{}", paths.state_json.file_name().unwrap_or_default().to_string_lossy()),
          });
          j.result = Some(state);
          info!("[Job {job_id_clone}] Done");
        }
        Err(e) => {
          j.status = JobStatus::Failed;
          j.message = "Failed".to_string();
          j.error = Some(e.to_string());
          info!("[Job {job_id_clone}] Failed: {e}");
        }
      }
    }
  });
}

// ── Start server ─────────────────────────────────────────────────────────────

pub async fn serve(port: u16) -> Result<()> {
  let addr = format!("0.0.0.0:{port}");
  let listener = tokio::net::TcpListener::bind(&addr).await?;
  info!("RoomReel API listening on http://localhost:{port}");
  info!("  POST http://localhost:{port}/api/run           (multipart image upload)");
  info!("  POST http://localhost:{port}/api/run/url       (JSON image URL)");
  info!("  GET  http://localhost:{port}/api/jobs/:id      (poll job status)");
  info!("  GET  http://localhost:{port}/                  (viewer.html)");
  axum::serve(listener, router()).await?;
  Ok(())
}
