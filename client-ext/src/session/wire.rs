//! The bytes between us and a server: plain to our own machine, TLS to anywhere else.

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// One connection, cheap to clone. One clone reads while another writes; two readers at once would steal each other's
/// bytes.
#[derive(Clone)]
pub struct Wire {
    tcp: Arc<TcpStream>,
    tls: Option<Arc<Mutex<ClientConnection>>>,
}

impl Wire {
    pub fn plain(tcp: TcpStream) -> Wire {
        Wire {
            tcp: Arc::new(tcp),
            tls: None,
        }
    }

    /// Speak TLS to `host`, which must show a certificate for that name from a public authority or from `extra`. The
    /// handshake happens with the first read and write.
    pub fn secure(tcp: TcpStream, host: &str, extra: Option<&Path>) -> Result<Wire, String> {
        let mut roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        if let Some(path) = extra {
            let wrong = |e: String| format!("certificate {}: {e}", path.display());
            let found = CertificateDer::pem_file_iter(path).map_err(|e| wrong(e.to_string()))?;
            for cert in found {
                let cert = cert.map_err(|e| wrong(e.to_string()))?;
                roots.add(cert).map_err(|e| wrong(e.to_string()))?;
            }
        }
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| e.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let name = ServerName::try_from(host.to_string())
            .map_err(|_| format!("{host} is not a server name"))?;
        let conn = ClientConnection::new(Arc::new(config), name).map_err(|e| e.to_string())?;
        Ok(Wire {
            tcp: Arc::new(tcp),
            tls: Some(Arc::new(Mutex::new(conn))),
        })
    }

    pub fn set_read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        self.tcp.set_read_timeout(limit)
    }

    /// No more from us; what the server still says can be read.
    pub fn close_writing(&self) {
        let _ = self.tcp.shutdown(Shutdown::Write);
    }

    pub fn close(&self) {
        let _ = self.tcp.shutdown(Shutdown::Both);
    }
}

fn held(conn: &Mutex<ClientConnection>) -> MutexGuard<'_, ClientConnection> {
    conn.lock().unwrap_or_else(|p| p.into_inner())
}

/// Send what TLS has ready.
fn send_ready(conn: &mut ClientConnection, mut tcp: &TcpStream) -> io::Result<()> {
    while conn.wants_write() {
        conn.write_tls(&mut tcp)?;
    }
    Ok(())
}

impl Read for Wire {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut tcp: &TcpStream = &self.tcp;
        let Some(conn) = &self.tls else {
            return tcp.read(buf);
        };
        let mut raw = [0u8; 8192];
        loop {
            match held(conn).reader().read(buf) {
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                // Frames say where they end, so a peer gone without a goodbye is only a closed connection.
                Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(0),
                done => return done,
            }
            // Not held while waiting for the server, or nothing could be sent meanwhile.
            let n = tcp.read(&mut raw)?;
            let mut conn = held(conn);
            let mut fresh = &raw[..n];
            loop {
                // With nothing left this tells TLS that the stream has ended.
                conn.read_tls(&mut fresh)?;
                if let Err(e) = conn.process_new_packets() {
                    // Tell them what was wrong with it, if they still listen.
                    let _ = send_ready(&mut conn, tcp);
                    return Err(io::Error::new(ErrorKind::InvalidData, e));
                }
                if fresh.is_empty() {
                    break;
                }
            }
            send_ready(&mut conn, tcp)?;
        }
    }
}

impl Write for Wire {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut tcp: &TcpStream = &self.tcp;
        match &self.tls {
            None => tcp.write(buf),
            Some(conn) => {
                let mut conn = held(conn);
                let n = conn.writer().write(buf)?;
                send_ready(&mut conn, tcp)?;
                Ok(n)
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
