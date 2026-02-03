use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use futures::{sink::SinkExt, stream::StreamExt};
use std::time::Duration;
use tokio::time::interval;

// Prepare a long text roughly 800 characters long.
// Repeating a segment to Ensure length.
const BASE_TEXT: &str = "这是一个测试WebSocket流式输出的服务端。我们将发送一段长文本来模拟大语言模型的回复。这段文字大概有800字左右。无论你发送什么，我都会回复这段内容。这是为了测试客户端的流式接收能力以及中断打断的能力。请注意观察接收到的文字流。Rust (Rust Programming Language) 是一种系统编程语言，专注于安全，尤其是并发安全，支持函数式和命令式以及泛型等编程范式的多范式语言。Rust 在语法上和 C++ 类似，但是设计者通过拒绝不安全的内存或 null 指针最终产生了保证内存安全的设计。Rust 是一门系统编程语言，专注于安全，尤其是并发安全。Rust 在语法上和 C++ 类似，但是设计者通过拒绝不安全的内存或 null 指针最终产生了保证内存安全的设计。";

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    let app = Router::new().route("/ws", get(ws_handler));

    let addr = "0.0.0.0:3000";
    println!("Websocket Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(socket: WebSocket) {
    let (mut sender, mut receiver) = socket.split();

    // Construct the full 800+ char text
    let mut full_text = String::new();
    while full_text.chars().count() < 800 {
        full_text.push_str(BASE_TEXT);
    }
    // Trim strictly to maybe just around 800-1000 to be safe, or just leave it large.
    // The requirement says "800 zi roughly".
    let chars: Vec<char> = full_text.chars().collect();
    let total_len = chars.len();

    let mut current_pos = 0;
    let mut is_streaming = false;
    let chunk_size = 5; // Small chunk size for smooth streaming effect
    
    // Timer for streaming interval
    let mut tick = interval(Duration::from_millis(50));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
             // Handle incoming messages
            msg = receiver.next() => {
                match msg {
                    Some(Ok(Message::Text(_text))) => {
                        println!("Received message. Restarting stream.");
                        // Reset stream
                        current_pos = 0;
                        is_streaming = true;
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        println!("Client disconnected.");
                        break;
                    }
                    Some(Err(e)) => {
                        println!("Error receiving: {:?}", e);
                        break;
                    }
                    _ => {} // Ignore binary/ping/pong for now
                }
            }

            // Handle streaming output
            _ = tick.tick() => {
                if is_streaming {
                    if current_pos < total_len {
                        let end = std::cmp::min(current_pos + chunk_size, total_len);
                        let chunk: String = chars[current_pos..end].iter().collect();
                        
                        if let Err(e) = sender.send(Message::Text(chunk)).await {
                             println!("Error sending: {:?}", e);
                             break;
                        }
                        current_pos = end;
                    } else {
                        is_streaming = false;
                        // Optional: Send a finish signal if needed, but text stream just stops.
                        // We can send a newline or just stop.
                    }
                }
            }
        }
    }
}
