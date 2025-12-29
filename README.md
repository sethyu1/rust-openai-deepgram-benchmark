# 🎤 Voice API Comparison Playground

A high-performance, real-time benchmarking application designed to compare transcription speed and accuracy between **OpenAI Whisper** and **Deepgram Nova**. 

Built with a robust **Rust** backend and a lightweight **Vanilla JS** frontend, this tool provides a side-by-side visualization of how these two leading AI transcription services perform under real-world streaming conditions.

## 🚀 Features

- **Real-time Transcription**: Streams audio from your microphone directly to OpenAI and Deepgram APIs via WebSockets.
- **Side-by-Side Comparison**: Watch transcripts appear in real-time from both services simultaneously.
- **Performance Benchmarking**:
    - **Response Time**: Accurate tracking of latency for each transcription chunk.
    - **Word/Char Count**: Real-time stats on transcription volume.
    - **Speed Difference**: Live calculation of which service is currently faster.
- **Modern UI**: A clean, responsive dashboard with visual indicators for connection status and "blinking" interim transcriptions.
- **Low Latency**: Optimized Rust backend using `axum` and `tokio` for minimal overhead.

## 🛠️ Tech Stack

- **Backend**: [Rust](https://www.rust-lang.org/)
    - `axum`: Web framework and WebSocket handling.
    - `tokio`: Async runtime.
    - `reqwest`: HTTP client for API communication.
- **Frontend**: 
    - HTML5 / CSS3 (Vanilla)
    - JavaScript (ES6+ Class-based architecture)
- **Services**:
    - [OpenAI Whisper (Real-time)](https://openai.com/index/whisper/)
    - [Deepgram Nova-2](https://deepgram.com/)

## ⚙️ Setup & Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- API Keys for OpenAI and Deepgram.

### Configuration

1. Clone the repository:
   ```bash
   git clone <your-repo-url>
   cd voice-comparison-playground
   ```

2. Create a `.env` file in the root directory (or use your existing `.env.local`):
   ```env
   OPENAI_API_KEY=your_openai_api_key_here
   DEEPGRAM_API_KEY=your_deepgram_api_key_here
   ```

### Running the Application

1. Start the server:
   ```bash
   cargo run
   ```

2. Open your browser and navigate to:
   ```
   http://localhost:3000
   ```

## 📖 How to Use

1. Click **"🎙️ Start Recording"** and grant microphone permissions.
2. Speak into your microphone.
3. Observe the transcripts appearing in the two panels:
    - **OpenAI Whisper**: Displays final segments.
    - **Deepgram Nova**: Displays interim results (italicized) and final results.
4. Check the **Speed Comparison** section at the bottom for live latency data.
5. Click **"⏹️ Stop Recording"** to end the session.

## 🤝 Contributing

Contributions are welcome! Feel free to open an issue or submit a pull request if you have ideas for new features or improvements.

## 📜 License

[MIT License](LICENSE)
