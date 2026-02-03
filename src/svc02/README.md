# Dumpling WebSocket Server

基于 Rust + mistral.rs (v0.7) + Qwen 2.5-14B-Instruct 的 WebSocket 服务，用于语音交互场景。

## 功能特点

- 基于 mistral.rs v0.7 的高性能 LLM 推理
- WebSocket 通信协议
- 支持 Qwen 2.5-14B-Instruct 模型
- 从魔搭社区(ModelScope)自动下载模型
- 支持流式和非流式响应
- 准备集成 WebRTC DataChannel

## 系统要求

- Rust 1.80+
- CUDA 12.x (推荐，用于 GPU 加速)
- Python 3.8+ (用于 ModelScope CLI)
- 至少 16GB RAM (量化后)
- 推荐 24GB+ 显存 (GPU)

## 安装步骤

### 1. 安装 ModelScope CLI

```bash
pip install -U modelscope
```

### 2. 配置 CUDA (可选但推荐)

确保已安装 CUDA 12.x 和 cuDNN。

### 3. 构建项目

```bash
cd server-end
cargo build --release
```

## 配置

首次运行会自动创建配置文件：
- Windows: `%APPDATA%\dumpling\ws-server\config.toml`
- Linux: `~/.config/dumpling/ws-server/config.toml`
- macOS: `~/Library/Application Support/dumpling/ws-server/config.toml`

默认配置：
```toml
bind_addr = "127.0.0.1"
port = 8765
modelscope_model_id = "qwen/Qwen2.5-14B-Instruct"
max_connections = 10
temperature = 0.7
max_tokens = 2048
top_p = 0.9
isq_type = "Q4_0"
```

## 运行

```bash
cargo run --release
```

首次运行时会自动从 ModelScope 下载模型，这可能需要较长时间。

## 测试客户端

项目包含一个 HTML 测试客户端 (`test-client.html`)，可以在浏览器中打开进行测试：

1. 启动服务器
2. 在浏览器中打开 `test-client.html`
3. 点击"连接服务器"按钮
4. 开始对话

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

## 客户端示例

```javascript
const ws = new WebSocket('ws://localhost:8765');

ws.onopen = () => {
    console.log('Connected to server');
};

ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);
    console.log('Received:', msg);

    if (msg.type === 'ChatComplete') {
        console.log('AI:', msg.data.content);
    }
};

// Send chat message
ws.send(JSON.stringify({
    type: 'Chat',
    data: {
        message: '你好，请介绍一下自己',
        history: [],
        stream: false
    }
}));
```

## 相关链接

- [mistral.rs crates.io](https://crates.io/crates/mistralrs)
- [mistral.rs GitHub](https://github.com/EricLBuehler/mistral.rs)
- [mistral.rs 文档](https://ericlbuehler.github.io/mistral.rs/mistralrs/)
- [Qwen2.5-14B-Instruct - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct)
- [Qwen2.5-14B-Instruct-GGUF - ModelScope](https://modelscope.cn/models/qwen/Qwen2.5-14B-Instruct-GGUF)

## 许可证

MIT
