use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::Config;

#[derive(Deserialize)]
struct ChatResponse {
  choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
  message: AssistantMessage,
}

#[derive(Deserialize)]
struct AssistantMessage {
  content: Option<String>,
}

pub struct LlmClient {
  http: Client,
  config: Config,
}

impl LlmClient {
  pub fn new(config: Config) -> Self {
    Self {
      http: Client::new(),
      config,
    }
  }

  /// Text-only chat completion.
  pub async fn chat(&self, system: &str, user: &str) -> Result<String> {
    let body = json!({
        "model": self.config.qwen_model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user",   "content": user}
        ]
    });
    self.call(&body).await
  }

  /// Vision chat — `image_source` is either a data URI (`data:image/…;base64,…`)
  /// or an https:// URL.
  pub async fn chat_vision(&self, prompt: &str, image_source: &str) -> Result<String> {
    let body = json!({
        "model": self.config.qwen_vision_model,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "image_url", "image_url": {"url": image_source}},
                {"type": "text",      "text": prompt}
            ]
        }]
    });
    self.call(&body).await
  }

  async fn call(&self, body: &Value) -> Result<String> {
    let resp = self
      .http
      .post(&self.config.qwen_endpoint)
      .bearer_auth(&self.config.qwen_api_key)
      .json(body)
      .send()
      .await
      .context("LLM HTTP request failed")?;

    let status = resp.status();
    if !status.is_success() {
      let text = resp.text().await.unwrap_or_default();
      bail!("LLM API error {}: {}", status, text);
    }

    let data: ChatResponse = resp.json().await.context("Failed to parse LLM response")?;
    data
      .choices
      .into_iter()
      .next()
      .and_then(|c| c.message.content)
      .ok_or_else(|| anyhow::anyhow!("LLM returned empty content"))
  }
}
