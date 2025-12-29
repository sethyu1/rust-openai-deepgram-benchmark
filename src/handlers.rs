use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Html,
    extract::Query,
    http::StatusCode,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Deserialize;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::services::{openai::OpenAIService, deepgram::DeepgramService};

#[derive(Deserialize)]
pub struct WsParams {
    service: String, // "openai" or "deepgram"
}

pub async fn serve_index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<WsParams>,
) -> impl axum::response::IntoResponse {
    let service_type = params.service;

    if service_type != "openai" && service_type != "deepgram" {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, service_type)))
}

async fn handle_socket(socket: WebSocket, service_type: String) {
    println!("New WebSocket connection for service: {}", service_type);

    let (sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    // Spawn task to forward messages from channel to WebSocket
    let mut send_task = tokio::spawn(async move {
        let mut sender = sender;
        while let Some(text) = rx.recv().await {
            if sender.send(Message::Text(text)).await.is_err() {
                break;
            }
        }
    });

    // Handle incoming WebSocket messages
    let session_id = Uuid::new_v4().to_string();
    let mut openai_service = if service_type == "openai" {
        match OpenAIService::new() {
            Ok(s) => Some(s),
            Err(e) => {
                let _ = tx.send(serde_json::json!({
                    "type": "error",
                    "service": "openai",
                    "message": e
                }).to_string());
                None
            }
        }
    } else {
        None
    };
 
    let mut deepgram_service = if service_type == "deepgram" {
        match DeepgramService::new() {
            Ok(s) => Some(s),
            Err(e) => {
                let _ = tx.send(serde_json::json!({
                    "type": "error",
                    "service": "deepgram",
                    "message": e
                }).to_string());
                None
            }
        }
    } else {
        None
    };

    let tx_clone = tx.clone();
    let session_id_clone = session_id.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Binary(audio_data) => {
                    if let Some(service) = &mut openai_service {
                        let _ = service.process_audio_chunk(&audio_data, &session_id_clone).await;
                    }

                    if let Some(service) = &mut deepgram_service {
                        let _ = service.process_audio_chunk(&audio_data, &session_id_clone).await;
                    }
                }
                Message::Text(text) => {
                    if text == "start" {
                        println!("Starting transcription session: {}", session_id_clone);

                        if let Some(service) = &mut openai_service {
                            if let Err(e) = service.start_session(&session_id_clone, tx_clone.clone()).await {
                                let _ = tx_clone.send(serde_json::json!({
                                    "type": "error",
                                    "service": "openai",
                                    "message": format!("Failed to start session: {}", e)
                                }).to_string());
                            }
                        }

                        if let Some(service) = &mut deepgram_service {
                            if let Err(e) = service.start_session(&session_id_clone, tx_clone.clone()).await {
                                let _ = tx_clone.send(serde_json::json!({
                                    "type": "error",
                                    "service": "deepgram",
                                    "message": format!("Failed to start session: {}", e)
                                }).to_string());
                            }
                        }
                    } else if text == "stop" {
                        println!("Stopping transcription session: {}", session_id_clone);

                        if let Some(service) = &mut openai_service {
                            service.end_session(&session_id_clone).await;
                        }

                        if let Some(service) = &mut deepgram_service {
                            service.end_session(&session_id_clone).await;
                        }
                    }
                }
                Message::Close(_) => {
                    println!("WebSocket closed for session: {}", session_id_clone);
                    break;
                }
                _ => {}
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    }
}
