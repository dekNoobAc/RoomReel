use anyhow::{Context, Result};
use reqwest::Client;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::info;

/// Download a URL to `dir/filename`. Returns the saved path.
pub async fn download(client: &Client, url: &str, dir: &Path, filename: &str) -> Result<PathBuf> {
  let dest = dir.join(filename);

  let resp = client
    .get(url)
    .send()
    .await
    .with_context(|| format!("GET {} failed", url))?;

  let status = resp.status();
  if !status.is_success() {
    anyhow::bail!("Download {} returned {}", url, status);
  }

  let bytes = resp
    .bytes()
    .await
    .with_context(|| format!("Reading body of {} failed", url))?;

  fs::write(&dest, &bytes)
    .await
    .with_context(|| format!("Writing {:?} failed", dest))?;

  info!("  saved → {:?} ({} KB)", dest, bytes.len() / 1024);
  Ok(dest)
}

/// Guess a file extension from a URL (falls back to the provided default).
pub fn ext_from_url<'a>(url: &str, default: &'a str) -> &'a str {
  // Take the path portion before any query string
  let path = url.split('?').next().unwrap_or(url);
  if path.ends_with(".png") {
    // Can't return borrowed from local — caller passes owned default anyway
    // Just signal via the default param trick isn't practical here;
    // keep it simple: check a fixed set of common extensions.
    "png"
  } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
    "jpg"
  } else if path.ends_with(".mp4") {
    "mp4"
  } else if path.ends_with(".mp3") {
    "mp3"
  } else if path.ends_with(".wav") {
    "wav"
  } else {
    default
  }
}
