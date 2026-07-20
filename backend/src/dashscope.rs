use anyhow::{Context, Result, anyhow, bail};
use reqwest::Client;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::sleep;
use tracing::info;

use crate::config::Config;

pub struct DashScopeClient {
  http: Client,
  config: Config,
}

impl DashScopeClient {
  pub fn new(config: Config) -> Self {
    Self {
      http: Client::new(),
      config,
    }
  }

  // ── Internal helpers ────────────────────────────────────────────────────

  /// Submit an async DashScope task, then poll until it succeeds or fails.
  async fn submit_and_poll(&self, path: &str, body: Value) -> Result<Value> {
    let url = format!("{}{}", self.config.dashscope_base_url, path);

    let resp = self
      .http
      .post(&url)
      .bearer_auth(&self.config.qwen_api_key)
      .header("X-DashScope-Async", "enable")
      .json(&body)
      .send()
      .await
      .context("DashScope submit request failed")?;

    let status = resp.status();
    if !status.is_success() {
      let text = resp.text().await.unwrap_or_default();
      bail!("DashScope submit error {}: {}", status, text);
    }

    let data: Value = resp
      .json()
      .await
      .context("Failed to parse DashScope submit response")?;

    let task_id = data["output"]["task_id"]
      .as_str()
      .ok_or_else(|| anyhow!("Missing task_id in response: {}", data))?
      .to_string();

    info!("DashScope task submitted: {}", task_id);
    self.poll_task(&task_id).await
  }

  async fn poll_task(&self, task_id: &str) -> Result<Value> {
    let url = format!(
      "{}/api/v1/tasks/{}",
      self.config.dashscope_base_url, task_id
    );

    for attempt in 1_u32..=60 {
      let resp: Value = self
        .http
        .get(&url)
        .bearer_auth(&self.config.qwen_api_key)
        .send()
        .await
        .context("DashScope poll request failed")?
        .json()
        .await
        .context("Failed to parse DashScope poll response")?;

      let task_status = resp["output"]["task_status"].as_str().unwrap_or("UNKNOWN");
      info!("  task {} → {} (attempt {})", task_id, task_status, attempt);

      match task_status {
        "SUCCEEDED" => return Ok(resp),
        "FAILED" => bail!("DashScope task {} failed: {}", task_id, resp),
        _ => {
          let wait_secs = if attempt <= 3 { 5 } else { 10 };
          sleep(Duration::from_secs(wait_secs)).await;
        }
      }
    }

    bail!("DashScope task {} timed out", task_id)
  }

  // ── Public API ───────────────────────────────────────────────────────────

  /// Image editing via wan2.7-image-pro: keep the original image structure,
  /// apply the edit instruction (swap furniture etc.).
  /// `image_source` is either a data-URI (`data:image/jpeg;base64,…`) or an https:// URL.
  pub async fn edit_image(&self, image_source: &str, prompt: &str) -> Result<String> {
    let body = json!({
      "model": self.config.image_gen_model,
      "input": {
        "messages": [
          {
            "role": "user",
            "content": [
              {"type": "image", "image": image_source},
              {"type": "text",  "text": prompt}
            ]
          }
        ]
      },
      "parameters": {
        "n": 1,
        "size": "2K",
        "watermark": false
      }
    });

    let result = self
      .submit_and_poll("/api/v1/services/aigc/image-generation/generation", body)
      .await?;

    result["output"]["results"][0]["url"]
      .as_str()
      .or_else(|| result["output"]["choices"][0]["message"]["content"][0]["image"].as_str())
      .map(str::to_string)
      .ok_or_else(|| anyhow!("No image URL in edit result: {}", result))
  }

  /// Image-to-video via happyhorse-1.1-i2v: returns the URL of the generated video.
  /// Uses a `media` array with type "first_frame" for the input image (wan2.7/HappyHorse format).
  pub async fn generate_video(&self, image_url: &str, prompt: &str) -> Result<String> {
    let body = json!({
        "model": self.config.image_to_video_model,
        "input": {
            "prompt": prompt,
            "media": [
                {
                    "type": "first_frame",
                    "url": image_url
                }
            ]
        },
        "parameters": {
            "resolution": "1080P",
            "duration": 15,
            "prompt_extend": true
        }
    });

    let result = self
      .submit_and_poll(
        "/api/v1/services/aigc/video-generation/video-synthesis",
        body,
      )
      .await?;

    result["output"]["video_url"]
      .as_str()
      .or_else(|| result["output"]["results"][0]["url"].as_str())
      .map(str::to_string)
      .ok_or_else(|| anyhow!("No video URL in result: {}", result))
  }

  /// Text-to-speech via qwen3-tts-flash: returns the URL of the synthesised audio.
  /// qwen3-tts-flash is synchronous — one POST, no polling needed.
  /// Endpoint: /api/v1/services/aigc/multimodal-generation/generation
  pub async fn synthesize_speech(&self, text: &str, voice: &str) -> Result<String> {
    let url = format!(
      "{}/api/v1/services/aigc/multimodal-generation/generation",
      self.config.dashscope_base_url
    );

    let body = json!({
        "model": self.config.tts_model,
        "input": {
            "text": text,
            "voice": voice
        },
        "parameters": {
            "language_type": "English"
        }
    });

    let resp = self
      .http
      .post(&url)
      .bearer_auth(&self.config.qwen_api_key)
      .json(&body)
      .send()
      .await
      .context("TTS request failed")?;

    let status = resp.status();
    if !status.is_success() {
      let text = resp.text().await.unwrap_or_default();
      bail!("TTS API error {}: {}", status, text);
    }

    let data: serde_json::Value = resp.json().await.context("Failed to parse TTS response")?;

    data["output"]["audio"]["url"]
      .as_str()
      .map(str::to_string)
      .ok_or_else(|| anyhow!("No audio URL in TTS response: {}", data))
  }
}
