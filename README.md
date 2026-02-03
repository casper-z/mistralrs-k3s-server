English | [简体中文](./README-CN.md)
# WebSocket Server

A WebSocket-based LLM inference service built with **Rust** + **mistral.rs (v0.7)** + **Qwen 2.5-14B-Instruct**, designed for Kubernetes environments.

## Technology Stack & Versions

| Component | Version | Description |
|-----------|---------|-------------|
| **Rust** | 1.80+ | Systems programming language |
| **mistral.rs** | 0.7 | High-performance LLM inference framework (GGUF support) |
| **CUDA** | 12.x | GPU-accelerated inference |
| **Model** | Qwen 2.5-14B-Instruct | GGUF format (Q4_K_M quantization) |

## Features

- **High-performance LLM inference with mistral.rs v0.7** - Using the latest mistral.rs framework for model inference
- **GGUF model support** - Efficient model quantization format with low memory footprint
- **WebSocket communication protocol** - Real-time bidirectional communication
- **Automatic model download from ModelScope**
- **Streaming and non-streaming response support**
- **Kubernetes + Helm deployment support** - Production-grade deployment configuration
- **WebRTC DataChannel integration ready**

## Directory Structure

```
github.casperz.mistralrs-k8s-server/
├── src/
│   ├── svc01/              # WebSocket test server
│   └── svc02/              # Main service - LLM WebSocket server (mistral.rs inference)
├── helm-chart/             # Kubernetes Helm Chart deployment configuration
├── dockerfile              # Docker image build
└── README.md               # This document
```

## Quick Start

### Build Server

```bash
# Build main service (svc02 - LLM inference service)
cd src/svc02
cargo build --release --features cuda

# Or build test service (svc01)
cd src/svc01
cargo build --release
```

### Docker Build

```bash
docker build -t dumpling-ws-server:latest .
```

### Helm Deployment to Kubernetes

```bash
# Add Helm repo (if available)
helm repo add dumpling https://example.com/charts

# Install
helm install dumpling ./helm-chart -n dumpling --create-namespace
```

## System Requirements

- **Rust 1.80+**
- **CUDA 12.x** (recommended for GPU-accelerated inference)
- **Python 3.8+** (for ModelScope CLI)
- At least **16GB RAM** (after quantization)
- Recommended **24GB+ VRAM** (GPU)

## Model Configuration

Default uses Qwen 2.5-14B-Instruct model (GGUF format):

```toml
[model]
modelscope_model_id = "qwen/Qwen2.5-14B-Instruct-GGUF"
isq_type = "Q4_K_M"  # Quantization type
temperature = 0.7
max_tokens = 2048
top_p = 0.9
```

## WebSocket Protocol

### Client Message

```json
{
  "type": "Chat",
  "data": {
    "id": "uuid",
    "message": "User message",
    "history": [
      {"role": "user", "content": "Previous message"},
      {"role": "assistant", "content": "Previous response"}
    ],
    "stream": false
  }
}
```

### Server Message

```json
{
  "type": "ChatComplete",
  "data": {
    "id": "uuid",
    "content": "AI response",
    "tok_per_sec": 25.5
  }
}
```

## Related Links

- [mistral.rs crates.io](https://crates.io/crates/mistralrs)
- [mistral.rs GitHub](https://github.com/EricLBuehler/mistral.rs)
- [mistral.rs Documentation](https://ericlbuehler.github.io/mistral.rs/mistralrs/)
- [Qwen2.5-14B-Instruct - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct)
- [Qwen2.5-14B-Instruct-GGUF - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct-GGUF)

## License

MIT
