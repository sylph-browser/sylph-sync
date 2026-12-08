use std::net::SocketAddr;

use axum::{Router, routing::get};

const DEFAULT_ADDR: &str = "127.0.0.1:8080";

fn app() -> Router {
    Router::new().route("/health", get(|| async { "ok" }))
}

fn bind_addr() -> Result<SocketAddr, String> {
    let raw = std::env::var("SYLPH_SYNC_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_owned());
    raw.parse()
        .map_err(|err| format!("SYLPH_SYNC_ADDR={raw}: {err}"))
}

#[tokio::main]
async fn main() {
    let addr = bind_addr().unwrap_or_else(|err| {
        eprintln!("sylph-sync: {err}");
        std::process::exit(2);
    });
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|err| {
            eprintln!("sylph-sync: cannot bind {addr}: {err}");
            std::process::exit(1);
        });
    println!("sylph-sync listening on {addr}");
    axum::serve(listener, app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn health_answers_ok() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app()).await.unwrap() });

        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream
            .write_all(b"GET /health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"));
        assert!(response.ends_with("ok"));
    }
}
