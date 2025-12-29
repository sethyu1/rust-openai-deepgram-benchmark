mod handlers;
mod services;

use axum::{
    routing::get,
    Router,
};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    // Load environment variables from .env.local
    match dotenv::from_filename(".env.local") {
        Ok(path) => println!("Loaded environment variables from: {:?}", path),
        Err(e) => println!("Warning: Could not load .env.local: {}", e),
    }

    // Verify critical environment variables
    if std::env::var("OPENAI_API_KEY").is_err() {
        println!("Error: OPENAI_API_KEY is not set!");
    }
    if std::env::var("DEEPGRAM_API_KEY").is_err() {
        println!("Error: DEEPGRAM_API_KEY is not set!");
    }

    // Build the application
    let app = Router::new()
        .route("/", get(handlers::serve_index))
        .route("/ws", get(handlers::websocket_handler))
        .layer(CorsLayer::permissive());

    // Run the server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
