use anyhow::Result;

#[derive(Debug, Clone)]
pub struct Config {
  /// OpenAI-compatible endpoint (chat completions)
  pub qwen_endpoint: String,
  pub qwen_api_key: String,
  pub qwen_model: String,
  pub qwen_vision_model: String,

  /// DashScope native API base URL (image / video / TTS)
  pub dashscope_base_url: String,
  pub image_gen_model: String,
  pub image_to_video_model: String,
  pub tts_model: String,
  pub tts_voice: String,
}

impl Config {
  pub fn from_env() -> Result<Self> {
    Ok(Config {
      qwen_endpoint: std::env::var("QWEN_ENDPOINT").unwrap_or_else(|_| {
        "https://dashscope-intl.aliyuncs.com/compatible-mode/v1/chat/completions".to_string()
      }),
      qwen_api_key: std::env::var("QWEN_API_KEY")?,
      qwen_model: std::env::var("QWEN_MODEL").unwrap_or_else(|_| "qwen3.7-max".to_string()),
      qwen_vision_model: std::env::var("QWEN_VISION_MODEL")
        .unwrap_or_else(|_| "qwen3.7-plus".to_string()),
      dashscope_base_url: std::env::var("DASHSCOPE_BASE_URL")
        .unwrap_or_else(|_| "https://dashscope-intl.aliyuncs.com".to_string()),
      image_gen_model: std::env::var("IMAGE_GEN_MODEL")
        .unwrap_or_else(|_| "wan2.7-image-pro".to_string()),
      image_to_video_model: std::env::var("IMAGE_TO_VIDEO_MODEL")
        .unwrap_or_else(|_| "happyhorse-1.1-i2v".to_string()),
      tts_model: std::env::var("TTS_MODEL").unwrap_or_else(|_| "qwen3-tts-flash".to_string()),
      tts_voice: std::env::var("TTS_VOICE").unwrap_or_else(|_| "Cherry".to_string()),
    })
  }
}
