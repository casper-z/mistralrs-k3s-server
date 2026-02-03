mod config;
mod model;
mod protocol;
mod server;
mod downloader;

use anyhow::Result;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber)
        .expect("setting default subscriber failed");

    info!("Starting Dumpling WebSocket Server...");

    // Load configuration
    let cfg = config::Config::load()?;
    info!("Configuration loaded: {:#?}", cfg);

    // Ensure model is downloaded
    if !cfg.model_path.exists() {
        info!("Model not found, downloading from ModelScope...");
        downloader::download_model(&cfg.modelscope_model_id, &cfg.model_path).await?;
    }

    // Initialize the LLM model
    info!("Loading LLM model from: {:?}", cfg.model_path);
    let llm = model::LlmService::new(&cfg).await?;
    let llm = Arc::new(llm);
    info!("Model loaded successfully!");

    // Start WebSocket server
    server::run_server(cfg, llm).await?;

    Ok(())
}
