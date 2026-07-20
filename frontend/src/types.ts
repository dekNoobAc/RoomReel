// Types mirroring the Rust backend structs

export interface RoomDescription {
  room_type: string
  size: string
  lighting: string
  existing_furniture: string[]
  style_cues: string[]
  condition: string
}

export interface PersonaOutput {
  persona: string
  reasoning: string
}

export interface DesignOutput {
  style: string
  palette: string[]
  furniture_needed: string[]
  reasoning: string
}

export interface StoryBeat {
  beat: number
  description: string
  narration: string
}

export interface StoryScript {
  character: string
  hook: string
  beats: StoryBeat[]
  emotional_arc: string
}

export interface PublisherOutput {
  caption: string
  hashtags: string[]
  cta: string
}

export interface PipelineState {
  image_path: string
  room_description?: RoomDescription
  persona?: PersonaOutput
  design?: DesignOutput
  staged_image_url?: string
  story?: StoryScript
  video_url?: string
  audio_url?: string
  publisher?: PublisherOutput
}

export interface OutputFiles {
  staged_room: string
  video: string
  voiceover: string
  final_reel: string
  subtitles: string
  output_json: string
}

export type JobStatus = 'queued' | 'running' | 'done' | 'failed'

export interface JobResponse {
  job_id: string
  status: JobStatus
  message: string
  progress: number
  total: number
  result?: PipelineState
  files?: OutputFiles
  error?: string
}
