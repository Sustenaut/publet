//! A peer that stops answering, and one that does not stop sending.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use publet_core::{Cid, HashAlg};
use publet_net::{Client, ClientError, Limits, wire};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

const MIB: usize = 1024 * 1024;

/// A peer that answers each request with `start` and then, for as long as the
/// client listens, with `piece` again and again, or with silence.
async fn peer(start: &'static str, piece: Option<Vec<u8>>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let piece = piece.clone();
            tokio::spawn(async move {
                let _ = stream.read(&mut [0; 4096]).await;
                let _ = stream.write_all(start.as_bytes()).await;
                match piece {
                    Some(piece) => while stream.write_all(&piece).await.is_ok() {},
                    None => std::future::pending().await,
                }
            });
        }
    });
    base
}

const STARTED: &str = "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n";

fn name() -> Cid {
    Cid::of(b"asked for", HashAlg::DEFAULT)
}

fn limits(read: Duration, pack: usize) -> Limits {
    let mut limits = Limits::default();
    (limits.read, limits.pack) = (read, pack);
    limits
}

// covers: Client::with_limits, Limits, ClientError
#[tokio::test]
async fn a_peer_that_stops_answering_is_given_up_on() {
    // Before it answers at all, and in the middle of an answer.
    for start in ["", STARTED] {
        let patience = limits(Duration::from_millis(200), MIB);
        let client = Client::with_limits(&peer(start, None).await, None, patience).unwrap();
        let waited = tokio::time::timeout(Duration::from_secs(20), client.pack(&name())).await;
        let gave_up = waited.unwrap();
        assert!(
            matches!(gave_up, Err(ClientError::Transport(_))),
            "{gave_up:?}"
        );
    }
}

// covers: Client::with_limits, Limits, ClientError
#[tokio::test]
async fn a_peer_that_does_not_stop_sending_is_given_up_on() {
    let base = peer(STARTED, Some(vec![0; 64 * 1024])).await;
    let client =
        Client::with_limits(&base, None, limits(Duration::from_secs(20), 2 * MIB)).unwrap();
    let at = |answer| match answer {
        ClientError::TooLarge { limit, .. } => Some(limit),
        _ => None,
    };
    let (of, pack, other) = (name(), Some(2 * MIB), Some(MIB));
    assert_eq!(at(client.pack(&of).await.unwrap_err()), pack);
    assert_eq!(at(client.delta(&of, 0, 1).await.unwrap_err()), pack);
    assert_eq!(at(client.object(&of).await.unwrap_err()), other);
    assert_eq!(at(client.declared_set().await.unwrap_err()), other);
    assert_eq!(at(client.checkpoints(&of).await.unwrap_err()), other);
    assert_eq!(at(client.proof(&of, &of, &of).await.unwrap_err()), other);
}

// covers: Client::with_limits, Limits
#[tokio::test]
async fn an_answer_as_large_as_the_limit_is_taken() {
    let pack = wire::pack(&[vec![7; 1000]]);
    let size = pack.len();
    let app = axum::Router::new().fallback(move || async move { pack });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    for (limit, taken) in [(size, true), (size - 1, false)] {
        let limits = limits(Duration::from_secs(20), limit);
        let client = Client::with_limits(&base, None, limits).unwrap();
        assert_eq!(client.pack(&name()).await.is_ok(), taken);
    }
}
