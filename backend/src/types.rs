use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomDescription {
  pub room_type: String,
  pub size: String,
  pub lighting: String,
  pub existing_furniture: Vec<String>,
  pub style_cues: Vec<String>,
  pub condition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaOutput {
  pub persona: String,
  pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignOutput {
  pub style: String,
  pub palette: Vec<String>,
  pub furniture_needed: Vec<String>,
  pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryBeat {
  pub beat: u8,
  pub description: String,
  pub narration: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryScript {
  pub character: String,
  pub hook: String,
  pub beats: Vec<StoryBeat>,
  pub emotional_arc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublisherOutput {
  pub caption: String,
  pub hashtags: Vec<String>,
  pub cta: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PipelineState {
  pub image_path: String,
  pub room_description: Option<RoomDescription>,
  pub persona: Option<PersonaOutput>,
  pub design: Option<DesignOutput>,
  pub staged_image_url: Option<String>,
  pub story: Option<StoryScript>,
  pub video_url: Option<String>,
  pub audio_url: Option<String>,
  pub publisher: Option<PublisherOutput>,
}
