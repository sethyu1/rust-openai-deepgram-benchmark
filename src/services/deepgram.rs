use reqwest::Client;
use std::collections::HashMap;
use tokio::sync::Mutex;
use std::sync::Arc;
use tokio::sync::mpsc;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message as WsMessage};
use url::Url;

#[derive(Clone)]
pub struct DeepgramService {
    _client: Client,
    api_key: String,
    sessions: Arc<Mutex<HashMap<String, DeepgramSession>>>,
}

struct DeepgramSession {
    _session_id: String,
    _start_time: std::time::Instant,
    tx: mpsc::UnboundedSender<Vec<u8>>,
}

impl DeepgramService {
    pub fn new() -> Result<Self, String> {
        let api_key = std::env::var("DEEPGRAM_API_KEY")
            .map_err(|_| "DEEPGRAM_API_KEY environment variable not set".to_string())?;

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
        
        let url = "wss://api.deepgram.com/v1/listen?model=nova-2&smart_format=true&encoding=opus&container=webm&interim_results=true";
        let url = Url::parse(url)?;
        
        let request = http::Request::builder()
            .uri(url.to_string())
            .header("Authorization", format!("Token {}", self.api_key))
            .header("Host", "api.deepgram.com")
            .header("Connection", "Upgrade")
            .header("Upgrade", "websocket")
            .header("Sec-WebSocket-Version", "13")
            .header("Sec-WebSocket-Key", tokio_tungstenite::tungstenite::handshake::client::generate_key())
            .body(())?;

        let (ws_stream, _) = connect_async(request).await?;
        let (mut write, mut read) = ws_stream.split();

        // Handle incoming results
        let result_tx_clone = result_tx.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = read.next().await {
                if let WsMessage::Text(text) = msg {
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(transcript) = json
                            .get("channel")
                            .and_then(|c| c.get("alternatives"))
                            .and_then(|a| a.get(0))
                            .and_then(|alt| alt.get("transcript"))
                            .and_then(|t| t.as_str()) 
                        {
                            if !transcript.is_empty() {
                                let is_final = json.get("is_final").and_then(|f| f.as_bool()).unwrap_or(false);
                                if is_final {
                                    println!("[Deepgram] FINAL: {}", transcript);
                                } else {
                                    println!("[Deepgram] INTERIM: {}", transcript);
                                }
                                let _ = result_tx_clone.send(serde_json::json!({
                                    "type": "transcript",
                                    "service": "deepgram",
                                    "text": transcript.to_string(),
                                    "is_final": is_final,
                                    "timestamp": chrono::Utc::now().timestamp_millis()
                                }).to_string());
                            }
                        }
                    }
                }
            }
        });

        // Send audio chunks
        tokio::spawn(async move {
            while let Some(chunk) = audio_rx.recv().await {
                if write.send(WsMessage::Binary(chunk)).await.is_err() {
                    break;
                }
            }
            let _ = write.send(WsMessage::Text("{\"type\": \"CloseStream\"}".to_string())).await;
        });

        let mut sessions = self.sessions.lock().await;
        sessions.insert(session_id.to_string(), DeepgramSession {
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
