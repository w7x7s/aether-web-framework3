use aether::prelude::*;

/// WebSocket echo server (optional feature: `websocket`).
///
/// Run:
///   cargo run -p aether-examples --bin websocket_echo --features websocket
///
/// Then connect with a WebSocket client, for example:
///   websocat ws://127.0.0.1:3000/ws
/// or from a browser console:
///   const ws = new WebSocket("ws://127.0.0.1:3000/ws"); ws.onmessage = e => console.log(e.data); ws.send("hello");
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);
    let mut app = AetherApp::with_config(config);

    app = app.get("/", |_req| {
        Response::html(
            "<!doctype html><html><body><h1>Aether WebSocket</h1>\
             <p>Connect a WebSocket client to <code>/ws</code>.</p></body></html>",
        )
    });

    // The route is a normal GET path; Aether performs the RFC 6455 upgrade when the
    // request asks for it. WebSocket is an HTTP/1.1 mechanism (over plaintext or TLS).
    app = app.ws("/ws", |_req, mut socket| async move {
        let _ = socket.send_text("connected to aether websocket").await;
        while let Ok(Some(message)) = socket.recv().await {
            match message {
                WsMessage::Text(text) => {
                    if socket.send_text(&text).await.is_err() {
                        break;
                    }
                }
                WsMessage::Binary(bytes) => {
                    if socket.send_binary(&bytes).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    println!("WebSocket echo listening on http://{addr}  (ws://{addr}/ws)");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}
