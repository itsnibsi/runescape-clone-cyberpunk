//! `GET /metrics` on this machine only: the page of `numbers`, over just enough HTTP/1.1 for a scraper or `curl`. One
//! request, one response, then closed.

use crate::numbers::NUMBERS;
use crate::persist::actor::unix_now;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tracing::{debug, warn};

/// A request head longer than this is not read.
const MOST_BYTES: usize = 4096;
/// Askers served at once; more wait their turn.
const MOST_AT_ONCE: usize = 8;
/// From accepting to having answered.
const PATIENCE: Duration = Duration::from_secs(5);

/// Listen on `127.0.0.1:port` (0 picks a free one) and answer until the process ends.
pub async fn serve(port: u16) -> io::Result<SocketAddr> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    let addr = listener.local_addr()?;
    let turns = Arc::new(Semaphore::new(MOST_AT_ONCE));
    tokio::spawn(async move {
        // The semaphore is never closed.
        while let Ok(turn) = turns.clone().acquire_owned().await {
            match listener.accept().await {
                Ok((stream, _)) => {
                    tokio::spawn(async move {
                        let _turn = turn;
                        match timeout(PATIENCE, answer(stream)).await {
                            Ok(Err(e)) => debug!(error = %e, "metrics request failed"),
                            Err(_) => debug!("metrics request timed out"),
                            Ok(Ok(())) => {}
                        }
                    });
                }
                Err(e) => {
                    warn!(error = %e, "metrics accept failed");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    });
    Ok(addr)
}

fn response(head: &[u8]) -> String {
    let line = head.split(|&b| b == b'\r').next().unwrap_or_default();
    let (status, body) = match line {
        b"GET /metrics HTTP/1.1" | b"GET /metrics HTTP/1.0" => ("200 OK", NUMBERS.page(unix_now())),
        _ => ("404 Not Found", "not found\n".to_string()),
    };
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; version=0.0.4; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

async fn answer(mut stream: TcpStream) -> io::Result<()> {
    let mut head = [0u8; MOST_BYTES];
    let mut read = 0;
    let whole = loop {
        if head[..read].windows(4).any(|w| w == b"\r\n\r\n") {
            break true;
        }
        if read == head.len() {
            break false;
        }
        let n = stream.read(&mut head[read..]).await?;
        if n == 0 {
            return Ok(());
        }
        read += n;
    };
    let asked: &[u8] = if whole { &head[..read] } else { &[] };
    stream.write_all(response(asked).as_bytes()).await?;
    stream.shutdown().await?;
    // Take what is left of a long request: closing on unread bytes would reset the connection and lose the answer.
    while stream.read(&mut head).await? != 0 {}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn ask(addr: SocketAddr, request: &[u8]) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(request).await.unwrap();
        stream.shutdown().await.unwrap();
        let mut said = String::new();
        timeout(Duration::from_secs(10), stream.read_to_string(&mut said))
            .await
            .unwrap()
            .unwrap();
        said
    }

    #[tokio::test]
    async fn the_page_is_served_on_this_machine_and_nothing_else_is() {
        let addr = serve(0).await.unwrap();
        assert!(addr.ip().is_loopback());
        let page = ask(addr, b"GET /metrics HTTP/1.1\r\nHost: x\r\n\r\n").await;
        assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
        assert!(page.contains("\nlast_neon_people_online "), "{page}");
        let (head, body) = page.split_once("\r\n\r\n").unwrap();
        assert!(head.contains(&format!("Content-Length: {}\r\n", body.len())));
        for other in [
            &b"GET / HTTP/1.1\r\n\r\n"[..],
            b"GET /metrics2 HTTP/1.1\r\n\r\n",
            b"POST /metrics HTTP/1.1\r\n\r\n",
            b"nonsense\r\n\r\n",
        ] {
            let said = ask(addr, other).await;
            assert!(said.starts_with("HTTP/1.1 404"), "{said}");
        }
        let mut long = b"GET /metrics HTTP/1.1\r\nX: ".to_vec();
        long.resize(MOST_BYTES * 2, b'a');
        let said = ask(addr, &long).await;
        assert!(said.starts_with("HTTP/1.1 404"), "{said}");
    }
}
