[English](./README.md) | 简体中文
# WebSocket Server

基于 **Rust** + **mistral.rs (v0.7)** + **Qwen 2.5-14B-Instruct** 的 WebSocket LLM 推理服务，专为 Kubernetes 环境设计。

## 技术栈与版本

| 组件 | 版本 | 说明 |
|------|------|------|
| **Rust** | 1.80+ | 系统编程语言 |
| **mistral.rs** | 0.7 | 高性能 LLM 推理框架 (GGUF 支持) |
| **CUDA** | 12.x | GPU 加速推理 |
| **模型** | Qwen 2.5-14B-Instruct | GGUF 格式 (Q4_K_M 量化) |

## 功能特点

- **基于 mistral.rs v0.7 的高性能 LLM 推理** - 使用最新的 mistral.rs 框架进行模型推理
- **GGUF 模型支持** - 高效的模型量化格式，低内存占用
- **WebSocket 通信协议** - 实时双向通信
- **从魔搭社区(ModelScope)自动下载模型**
- **支持流式和非流式响应**
- **Kubernetes + Helm 部署支持** - 生产级部署配置
- **准备集成 WebRTC DataChannel**

## 目录结构

```
github.casperz.mistralrs-k8s-server/
├── src/
│   ├── svc01/              # WebSocket 测试服务端
│   └── svc02/              # 主服务 - LLM WebSocket 服务 (mistral.rs 推理)
├── helm-chart/             # Kubernetes Helm Chart 部署配置
├── dockerfile              # Docker 镜像构建
└── README.md               # 本文档
```

## 快速开始

### 服务端构建

```bash
# 构建主服务 (svc02 - LLM 推理服务)
cd src/svc02
cargo build --release --features cuda

# 或构建测试服务 (svc01)
cd src/svc01
cargo build --release
```

### Docker 构建

```bash
docker build -t dumpling-ws-server:latest .
```

### Helm 部署到 Kubernetes

```bash
# 添加 Helm 仓库 (如果有)
helm repo add dumpling https://example.com/charts

# 安装
helm install dumpling ./helm-chart -n dumpling --create-namespace
```

## 系统要求

- **Rust 1.80+**
- **CUDA 12.x** (推荐，用于 GPU 加速推理)
- **Python 3.8+** (用于 ModelScope CLI)
- 至少 **16GB RAM** (量化后)
- 推荐 **24GB+ 显存** (GPU)

## 模型配置

默认使用 Qwen 2.5-14B-Instruct 模型（GGUF 格式）：

```toml
[model]
modelscope_model_id = "qwen/Qwen2.5-14B-Instruct-GGUF"
isq_type = "Q4_K_M"  # 量化类型
temperature = 0.7
max_tokens = 2048
top_p = 0.9
```

## WebSocket 协议

### 客户端消息

```json
{
  "type": "Chat",
  "data": {
    "id": "uuid",
    "message": "用户消息",
    "history": [
      {"role": "user", "content": "之前的消息"},
      {"role": "assistant", "content": "之前的回复"}
    ],
    "stream": false
  }
}
```

### 服务器消息

```json
{
  "type": "ChatComplete",
  "data": {
    "id": "uuid",
    "content": "AI 回复",
    "tok_per_sec": 25.5
  }
}
```

## 相关链接

- [mistral.rs crates.io](https://crates.io/crates/mistralrs)
- [mistral.rs GitHub](https://github.com/EricLBuehler/mistral.rs)
- [mistral.rs 文档](https://ericlbuehler.github.io/mistral.rs/mistralrs/)
- [Qwen2.5-14B-Instruct - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct)
- [Qwen2.5-14B-Instruct-GGUF - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct-GGUF)

## 许可证

MIT
