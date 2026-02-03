use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_tungstenite::{
    accept_hdr_async,
    tungstenite::handshake::server::{Request, Response},
    tungstenite::protocol::Message,
};
use tracing::{debug, error, info, warn};

use crate::config::Config;
use crate::model::LlmService;
use crate::protocol::{ClientMessage, ServerMessage};

/// Run the WebSocket server
pub async fn run_server(config: Config, llm: Arc<LlmService>) -> Result<()> {
    let addr: SocketAddr = config
        .ws_address()
        .parse()
        .context("Invalid bind address")?;

    let listener = TcpListener::bind(&addr)
        .await
        .context("Failed to bind to address")?;

    info!("WebSocket server listening on: ws://{}", addr);

    // Track active connections
    let active_connections = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let active_count = active_connections.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if active_count >= config.max_connections {
            active_connections.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            warn!("Max connections reached, rejecting: {}", peer_addr);
            drop(stream);
            continue;
        }

        info!("New connection from: {}", peer_addr);

        let llm = Arc::clone(&llm);
        let config = config.clone();
        let active_connections = Arc::clone(&active_connections);

        tokio::spawn(async move {
            // Handle WebSocket connection with callback for headers
            let ws_stream = match accept_hdr_async(stream, |req: &Request, response: Response| {
                info!("WebSocket handshake from: {}", req.uri().path());
                // You can modify headers here if needed
                Ok(response)
            }).await {
                Ok(ws) => ws,
                Err(e) => {
                    error!("WebSocket handshake error: {}", e);
                    active_connections.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
            };

            // Split the stream into write and read parts
            let (mut ws_sender, mut ws_receiver) = ws_stream.split();

            // Send welcome message
            let welcome = ServerMessage::Status {
                message: "Connected to Dumpling WebSocket Server".to_string(),
            };
            if let Ok(json) = welcome.to_json() {
                let _ = ws_sender.send(Message::Text(json.into())).await;
            }

            // Handle messages
            loop {
                match ws_receiver.next().await {
                    Some(Ok(Message::Text(text))) => {
                        if let Err(e) = handle_client_message(&text, &mut ws_sender, &llm, &config).await {
                            error!("Error handling message: {}", e);
                            let error_msg = ServerMessage::Error {
                                id: None,
                                error: e.to_string(),
                            };
                            if let Ok(json) = error_msg.to_json() {
                                let _ = ws_sender.send(Message::Text(json.into())).await;
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        info!("Client requested close");
                        break;
                    }
                    Some(Err(e)) => {
                        error!("WebSocket error: {}", e);
                        break;
                    }
                    Some(Ok(_)) => {
                        // Ignore other message types (ping, pong, binary)
                    }
                    None => {
                        info!("Connection closed by client");
                        break;
                    }
                }
            }

            active_connections.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            info!("Connection closed: {}", peer_addr);
        });
    }

    Ok(())
}

async fn handle_client_message(
    text: &str,
    ws_sender: &mut futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>, Message>,
    llm: &Arc<LlmService>,
    config: &Config,
) -> Result<()> {
    let client_msg: ClientMessage = serde_json::from_str(text)
        .context("Failed to parse client message")?;

    match client_msg {
        ClientMessage::Chat { id, message, history, stream: _stream } => {
            debug!("Chat request {}: {}", id, message);

            let response = llm
                .chat_completion(
                    &message,
                    &history,
                    config.temperature,
                    config.max_tokens,
                    config.top_p,
                )
                .await;

            match response {
                Ok(resp) => {
                    let server_msg = ServerMessage::ChatComplete {
                        id,
                        content: resp.content,
                        tok_per_sec: resp.tok_per_sec,
                    };
                    ws_sender
                        .send(Message::Text(server_msg.to_json()?.into()))
                        .await?;
                }
                Err(e) => {
                    let server_msg = ServerMessage::Error {
                        id: Some(id),
                        error: e.to_string(),
                    };
                    ws_sender
                        .send(Message::Text(server_msg.to_json()?.into()))
                        .await?;
                }
            }
        }
        ClientMessage::Ping => {
            ws_sender.send(Message::Text(ServerMessage::Pong.to_json()?.into())).await?;
        }
    }

    Ok(())
}
