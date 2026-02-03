use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::info;

/// Fixed model path on server (GGUF format)
const SERVER_MODEL_PATH: &str = "/home/server/repositories/casper2887.dumpling/container/sample002-a1/models/Qwen2.5-14B-Instruct-GGUF";

/// GGUF model files (Q4_K_M split into 3 files)
const GGUF_FILES: &[&str] = &[
    "qwen2.5-14b-instruct-q4_k_m-00001-of-00003.gguf",
    "qwen2.5-14b-instruct-q4_k_m-00002-of-00003.gguf",
    "qwen2.5-14b-instruct-q4_k_m-00003-of-00003.gguf",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Server bind address
    pub bind_addr: String,
    /// Server port
    pub port: u16,
    /// ModelScope model ID
    pub modelscope_model_id: String,
    /// Local model path (will be derived if not set)
    #[serde(skip_serializing)]
    pub model_path: PathBuf,
    /// GGUF model filenames (split files)
    pub gguf_files: Vec<String>,
    /// Maximum concurrent connections
    pub max_connections: usize,
    /// Model sampling temperature
    pub temperature: f32,
    /// Maximum tokens to generate
    pub max_tokens: u32,
    /// Top-p sampling
    pub top_p: f32,
    /// Quantization type (not used for GGUF)
    #[serde(default)]
    pub isq_type: String,
}

impl Default for Config {
    fn default() -> Self {
        let model_path = PathBuf::from(SERVER_MODEL_PATH);

        Self {
            bind_addr: "127.0.0.1".to_string(),
            port: 8765,
            modelscope_model_id: "qwen/Qwen2.5-14B-Instruct-GGUF".to_string(),
            model_path,
            gguf_files: GGUF_FILES.iter().map(|s| s.to_string()).collect(),
            max_connections: 10,
            temperature: 0.7,
            max_tokens: 2048,
            top_p: 0.9,
            isq_type: "Q4_0".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        // Fixed server model path
        let default_model_path = PathBuf::from(SERVER_MODEL_PATH);

        // Config file in project directory
        let project_dir = std::env::current_dir()
            .context("Unable to determine current directory")?;
        let config_file = project_dir.join("config.toml");

        if config_file.exists() {
            let contents = std::fs::read_to_string(&config_file)
                .context("Failed to read config file")?;
            let mut cfg: Config = toml::from_str(&contents)
                .context("Failed to parse config file")?;

            // Ensure model_path is set
            if cfg.model_path.as_os_str().is_empty() {
                cfg.model_path = default_model_path;
            }
            // Ensure gguf_files is set
            if cfg.gguf_files.is_empty() {
                cfg.gguf_files = GGUF_FILES.iter().map(|s| s.to_string()).collect();
            }
            Ok(cfg)
        } else {
            // Create default config
            let cfg = Config::default();
            // Save default config to project directory
            let toml_str = toml::to_string_pretty(&cfg)
                .context("Failed to serialize config")?;
            std::fs::write(&config_file, toml_str)
                .context("Failed to write config file")?;
            info!("Created default config at: {:?}", config_file);
            info!("Model path: {:?}", default_model_path);
            info!("GGUF files: {:?}", GGUF_FILES);
            Ok(cfg)
        }
    }

    pub fn ws_address(&self) -> String {
        format!("{}:{}", self.bind_addr, self.port)
    }
}
