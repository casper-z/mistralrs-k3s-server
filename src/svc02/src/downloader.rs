use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use futures_util::StreamExt;
use tracing::info;

/// Download model from ModelScope
pub async fn download_model(model_id: &str, target_path: &Path) -> Result<()> {
    info!("Starting model download from ModelScope: {}", model_id);

    // Create target directory
    fs::create_dir_all(target_path)
        .await
        .context("Failed to create model directory")?;

    // For now, we'll use a simpler approach:
    // 1. Try to use modelscope CLI if available
    // 2. Fall back to manual download instructions

    info!("Attempting to download using ModelScope CLI...");

    // Check if modelscope is available
    let check_cmd = tokio::process::Command::new("modelscope")
        .arg("--version")
        .output()
        .await;

    if check_cmd.is_ok() {
        info!("ModelScope CLI found, downloading...");

        let status = tokio::process::Command::new("modelscope")
            .arg("download")
            .arg("--model")
            .arg(model_id)
            .arg("--local_dir")
            .arg(target_path)
            .status()
            .await
            .context("Failed to execute modelscope download")?;

        if status.success() {
            info!("Model downloaded successfully!");
            return Ok(());
        } else {
            return Err(anyhow::anyhow!("ModelScope download failed with status: {:?}", status));
        }
    }

    // Fallback: Provide manual download instructions
    info!("ModelScope CLI not found. Please install it first:");
    info!("  pip install -U modelscope");
    info!("Then run:");
    info!("  modelscope download --model={} --local_dir={}",
          model_id, target_path.display());

    Err(anyhow::anyhow!(
        "ModelScope CLI not found. Please install it with: pip install -U modelscope"
    ))
}

/// Verify that the model directory contains necessary files
pub async fn verify_model(model_path: &Path) -> Result<bool> {
    let required_files = vec![
        "config.json",
        "tokenizer.json",
        "model.safetensors",
    ];

    let mut all_exist = true;
    for file in &required_files {
        let path = model_path.join(file);
        if !path.exists() {
            all_exist = false;
            break;
        }
    }

    Ok(all_exist)
}

/// Download a single file with progress bar
async fn download_file_with_progress(url: &str, dest: &Path) -> Result<()> {
    let response = reqwest::get(url).await?;

    let total_size = response.content_length().unwrap_or(0);

    let pb = ProgressBar::new(total_size);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
        .unwrap()
        .progress_chars("#>-"));

    let mut file = fs::File::create(dest).await?;
    let mut downloaded = 0u64;
    let mut stream = response.bytes_stream();

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result?;
        file.write_all(&chunk).await?;
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        pb.set_position(downloaded);
    }

    file.flush().await?;
    pb.finish_with_message("Download complete!");

    Ok(())
}
