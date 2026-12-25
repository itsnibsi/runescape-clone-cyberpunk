//! Signing in to a server with accounts without holding up the game: a thread does it and the game asks how it is
//! going each frame. Dropping a [`SigningIn`] calls it off, saying goodbye to the server.

use super::{Account, ConnectOptions, Session, SessionError, Watch};
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How a sign-in stands.
pub enum Progress {
    Connecting,
    /// The server is full: our place in line, from 1.
    InLine(u32),
    In(Box<Session>),
    Failed(SessionError),
}

enum News {
    Queued(u32),
    Done(Result<Box<Session>, SessionError>),
}

#[derive(Default)]
struct CallOff {
    off: AtomicBool,
    /// Held while the outcome changes hands, so that a session is never left in a channel nobody will read.
    gate: Mutex<()>,
}

impl CallOff {
    fn gate(&self) -> MutexGuard<'_, ()> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct SigningIn {
    news: Receiver<News>,
    call_off: Arc<CallOff>,
    place: Option<u32>,
}

impl SigningIn {
    /// Look the account's host up, connect to it at `port` and sign in, waiting in line if there is one.
    pub fn start(port: u16, account: Account, opts: ConnectOptions) -> SigningIn {
        let (tx, news) = mpsc::channel();
        let call_off = Arc::new(CallOff::default());
        let theirs = call_off.clone();
        let failed = tx.clone();
        let spawned = std::thread::Builder::new()
            .name("client-sign-in".into())
            .spawn(move || {
                let outcome = look_up(&account.host, port).and_then(|addrs| {
                    let mut queued = |place| {
                        let _ = tx.send(News::Queued(place));
                    };
                    let watch = Watch {
                        off: &theirs.off,
                        queued: &mut queued,
                    };
                    Session::sign_in_watched(&addrs, &account, opts, watch)
                });
                let gate = theirs.gate();
                if theirs.off.load(Ordering::SeqCst) {
                    drop(gate);
                    if let Ok(session) = outcome {
                        session.leave();
                    }
                } else {
                    let _ = tx.send(News::Done(outcome.map(Box::new)));
                }
            });
        if let Err(e) = spawned {
            let _ = failed.send(News::Done(Err(SessionError::Io(e.to_string()))));
        }
        SigningIn {
            news,
            call_off,
            place: None,
        }
    }

    /// How it stands now. `In` and `Failed` are told once. Never blocks.
    pub fn poll(&mut self) -> Progress {
        while let Ok(news) = self.news.try_recv() {
            match news {
                News::Queued(place) => self.place = Some(place),
                News::Done(Ok(session)) => return Progress::In(session),
                News::Done(Err(why)) => return Progress::Failed(why),
            }
        }
        self.place.map_or(Progress::Connecting, Progress::InLine)
    }
}

impl Drop for SigningIn {
    fn drop(&mut self) {
        let _gate = self.call_off.gate();
        self.call_off.off.store(true, Ordering::SeqCst);
        while let Ok(news) = self.news.try_recv() {
            if let News::Done(Ok(session)) = news {
                session.leave();
            }
        }
    }
}

fn look_up(host: &str, port: u16) -> Result<Vec<SocketAddr>, SessionError> {
    match (host, port).to_socket_addrs().map(Vec::from_iter) {
        Ok(found) if !found.is_empty() => Ok(found),
        Ok(_) => Err(SessionError::Io(format!("no address for {host}"))),
        Err(e) => Err(SessionError::Io(format!("cannot find {host}: {e}"))),
    }
}
