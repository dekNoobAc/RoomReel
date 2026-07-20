mod agents;
mod config;
mod dashscope;
mod downloader;
mod llm;
mod merger;
mod pipeline;
mod server;
mod subtitler;
mod types;
mod utils;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
  tracing_subscriber::fmt()
    .with_env_filter(
      tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
    )
    .init();

  dotenv::dotenv().ok();

  let args: Vec<String> = std::env::args().collect();

  // cargo run -- serve          → start HTTP API server on :3000
  // cargo run                   → run pipeline locally (default)
  // cargo run -- <image_path>   → run pipeline with custom image
  if args.get(1).map(|s| s.as_str()) == Some("serve") {
    let port: u16 = std::env::var("PORT")
      .ok()
      .and_then(|p| p.parse().ok())
      .unwrap_or(3000);
    server::serve(port).await?;
  } else {
    let image_path = args.get(1).cloned().unwrap_or_else(|| {
      "/Users/jfkongphop/Documents/GitHub/RoomReel/backend/room.jpg".to_string()
    });
    println!("\n╔══════════════════════════════════════╗");
    println!("║     RoomReel — Pipeline              ║");
    println!("╚══════════════════════════════════════╝");
    println!("  Image: {}\n", image_path);

    let out_dir = std::path::Path::new("output");
    let (_state, paths) = pipeline::run(&image_path, out_dir, |step, total, msg| {
      println!("[{step}/{total}] {msg}");
    })
    .await?;

    println!("\n╔══════════════════════════════════════╗");
    println!("║            Pipeline Complete         ║");
    println!("╚══════════════════════════════════════╝");
    println!("  final_reel  : {}", paths.final_reel.display());
    println!("  subtitles   : {}", paths.subtitles.display());
    println!("  staged_room : {}", paths.staged_room.display());
    println!("  output.json : {}", paths.state_json.display());
    println!("\n  Token budget: 8 API calls (vs ~15+ naive)");
  }

  Ok(())
}
