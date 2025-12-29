use reqwest::Client;
use std::collections::HashMap;
use tokio::sync::Mutex;
use std::sync::Arc;
use tokio::sync::mpsc;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message as WsMessage};
use url::Url;
use chrono;
use serde_json;

#[derive(Clone)]
pub struct OpenAIService {
    _client: Client,
    api_key: String,
    sessions: Arc<Mutex<HashMap<String, OpenAISession>>>,
}

struct OpenAISession {
    _session_id: String,
    _start_time: std::time::Instant,
    tx: mpsc::UnboundedSender<Vec<u8>>,
}

impl OpenAIService {
    pub fn new() -> Result<Self, String> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .map_err(|_| "OPENAI_API_KEY environment variable not set".to_string())?;

        Ok(Self {
            _client: Client::new(),
            api_key,
            sessions: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub async fn start_session(
        &self, 
        session_id: &str,
        result_tx: mpsc::UnboundedSender<String>
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let (audio_tx, mut audio_rx) = mpsc::unbounded_channel::<Vec<u8>>();
        
        let url = "wss://api.openai.com/v1/realtime?model=gpt-4o-realtime-preview-2024-10-01";
        let url = Url::parse(url)?;
        
        let request = http::Request::builder()
            .uri(url.to_string())
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("openai-beta", "realtime=v1")
            .header("Host", "api.openai.com")
            .header("Connection", "Upgrade")
            .header("Upgrade", "websocket")
            .header("Sec-WebSocket-Version", "13")
            .header("Sec-WebSocket-Key", tokio_tungstenite::tungstenite::handshake::client::generate_key())
            .body(())?;

        let (ws_stream, _) = connect_async(request).await?;
        let (mut write, mut read) = ws_stream.split();

        let session_update = serde_json::json!({
            "type": "session.update",
            "session": {
                "modalities": ["text"],
                "input_audio_format": "pcm16",
                "input_audio_transcription": {
                    "model": "whisper-1"
                },
                "turn_detection": {
                    "type": "server_vad",
                    "threshold": 0.5,
                    "prefix_padding_ms": 300,
                    "silence_duration_ms": 500
                }
            }
        });
        write.send(WsMessage::Text(session_update.to_string())).await?;

        // Handle incoming results
        let result_tx_clone = result_tx.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = read.next().await {
                if let WsMessage::Text(text) = msg {
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some("conversation.item.input_audio_transcription.completed") = json.get("type").and_then(|t| t.as_str()) {
                            if let Some(transcript) = json.get("transcript").and_then(|t| t.as_str()) {
                                println!("[OpenAI] Transcript: {}", transcript);
                                let _ = result_tx_clone.send(serde_json::json!({
                                    "type": "transcript",
                                    "service": "openai",
                                    "text": transcript.to_string(),
                                    "timestamp": chrono::Utc::now().timestamp_millis()
                                }).to_string());
                            }
                        } else if let Some("error") = json.get("type").and_then(|t| t.as_str()) {
                            println!("[OpenAI Realtime Error] {:?}", json);
                        }
                    }
                }
            }
        });

        // Send audio chunks
        tokio::spawn(async move {
            use base64::Engine;
            while let Some(chunk) = audio_rx.recv().await {
                let base64_audio = base64::engine::general_purpose::STANDARD.encode(&chunk);
                let audio_append = serde_json::json!({
                    "type": "input_audio_buffer.append",
                    "audio": base64_audio
                });
                if write.send(WsMessage::Text(audio_append.to_string())).await.is_err() {
                    break;
                }
            }
        });

        let mut sessions = self.sessions.lock().await;
        sessions.insert(session_id.to_string(), OpenAISession {
            _session_id: session_id.to_string(),
            _start_time: std::time::Instant::now(),
            tx: audio_tx,
        });

        Ok(())
    }

    pub async fn end_session(&self, session_id: &str) {
        let mut sessions = self.sessions.lock().await;
        sessions.remove(session_id);
    }

    pub async fn process_audio_chunk(
        &self,
        audio_data: &[u8],
        session_id: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let sessions = self.sessions.lock().await;
        if let Some(session) = sessions.get(session_id) {
            let _ = session.tx.send(audio_data.to_vec());
        }
        Ok(())
    }
}
