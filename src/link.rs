//! The live connection to the mixer: connect, keep alive, reconnect, mirror mixer state.
//!
//! Spec: `specs/mixer-connection.md`.
//!
//! One background thread owns the socket. Commands reach it through a channel, so sending
//! never blocks the caller (the MIDI thread).

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Error as WsError, Message, WebSocket};

use crate::protocol;

/// Called from background threads whenever something changed that the window should redraw.
pub type Notify = Arc<dyn Fn() + Send + Sync>;

/// Paths to try, in order. The Ui web app uses the first; the second is a fallback.
const PATHS: [&str; 2] = ["/socket.io/1/websocket", "/"];
const CONNECT_TIMEOUT: Duration = Duration::from_millis(1500);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(2);
/// How often the socket is checked for incoming data when idle. Outgoing commands wake it at once.
const POLL: Duration = Duration::from_millis(2);
const MAX_UNSENT: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Disconnected,
    Connecting,
    Connected,
}

impl Status {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Status::Connecting,
            2 => Status::Connected,
            _ => Status::Disconnected,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Wait between connection attempts.
    pub retry: Duration,
    /// Time between `ALIVE` frames.
    pub keepalive: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            retry: Duration::from_secs(2),
            keepalive: Duration::from_secs(1),
        }
    }
}

enum Cmd {
    /// A complete frame to write.
    Send(String),
    /// Switch to this (already normalized) host, or to none.
    SetHost(Option<String>),
}

struct Shared {
    status: AtomicU8,
    values: Mutex<HashMap<String, f32>>,
    notify: Notify,
}

impl Shared {
    fn set_status(&self, status: Status) {
        let old = self.status.swap(status as u8, Ordering::Release);
        if old != status as u8 {
            (self.notify)();
        }
    }
}

/// Handle to the mixer connection. Dropping it stops the background thread.
pub struct Link {
    tx: Sender<Cmd>,
    shared: Arc<Shared>,
}

/// Turn what a person typed into `host:port`. Returns `None` for an empty address.
pub fn normalize_host(input: &str) -> Option<String> {
    let s = input.trim();
    let s = ["http://", "https://", "ws://"]
        .iter()
        .find_map(|p| s.strip_prefix(p))
        .unwrap_or(s);
    let host = s.split('/').next().unwrap_or("");
    if host.is_empty() {
        None
    } else if host.contains(':') {
        Some(host.to_string())
    } else {
        Some(format!("{host}:80"))
    }
}

impl Link {
    pub fn spawn(host: &str, options: Options, notify: Notify) -> Link {
        let (tx, rx) = mpsc::channel();
        let shared = Arc::new(Shared {
            status: AtomicU8::new(Status::Disconnected as u8),
            values: Mutex::new(HashMap::new()),
            notify,
        });
        let thread_shared = Arc::clone(&shared);
        let host = normalize_host(host);
        thread::Builder::new()
            .name("mixer-link".into())
            .spawn(move || run(rx, thread_shared, host, options))
            .expect("failed to start the mixer link thread");
        Link { tx, shared }
    }

    pub fn set_host(&self, host: &str) {
        let _ = self.tx.send(Cmd::SetHost(normalize_host(host)));
    }

    pub fn status(&self) -> Status {
        Status::from_u8(self.shared.status.load(Ordering::Acquire))
    }

    /// Set `path` on the mixer. Returns `false`, doing nothing, when not connected.
    pub fn send_set(&self, path: &str, value: f32) -> bool {
        if self.status() != Status::Connected {
            return false;
        }
        self.shared.values.lock().insert(path.to_owned(), value);
        self.tx
            .send(Cmd::Send(protocol::set_frame(path, value)))
            .is_ok()
    }

    /// The last known value of `path`, from the mixer or from our own commands.
    pub fn value(&self, path: &str) -> Option<f32> {
        self.shared.values.lock().get(path).copied()
    }
}

enum Outcome {
    Lost,
    HostChanged(Option<String>),
    Quit,
}

fn run(rx: Receiver<Cmd>, shared: Arc<Shared>, mut host: Option<String>, options: Options) {
    loop {
        let Some(current) = host.clone() else {
            shared.set_status(Status::Disconnected);
            match rx.recv() {
                Ok(Cmd::SetHost(h)) => host = h,
                Ok(Cmd::Send(_)) => {}
                Err(_) => return,
            }
            continue;
        };

        shared.set_status(Status::Connecting);
        match open(&current) {
            Ok(mut ws) => {
                shared.set_status(Status::Connected);
                let outcome = session(&mut ws, &rx, &shared, &options, &current);
                shared.values.lock().clear();
                shared.set_status(Status::Disconnected);
                match outcome {
                    Outcome::Quit => return,
                    Outcome::HostChanged(h) => {
                        host = h;
                        continue;
                    }
                    Outcome::Lost => {}
                }
            }
            Err(_) => shared.set_status(Status::Disconnected),
        }

        // Wait before the next attempt. A new address skips the wait; commands are dropped.
        let deadline = Instant::now() + options.retry;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left) {
                Ok(Cmd::SetHost(h)) => {
                    host = h;
                    break;
                }
                Ok(Cmd::Send(_)) => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn open(host: &str) -> Result<WebSocket<TcpStream>, String> {
    let addr: SocketAddr = host
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or_else(|| "address did not resolve".to_string())?;
    let mut last = String::from("could not connect");
    for path in PATHS {
        // A fresh TCP connection per path: the server closes it when it refuses a handshake.
        let stream =
            TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT).map_err(|e| e.to_string())?;
        match upgrade(stream, host, path) {
            Ok(ws) => return Ok(ws),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn upgrade(stream: TcpStream, host: &str, path: &str) -> Result<WebSocket<TcpStream>, String> {
    let io = |e: io::Error| e.to_string();
    stream.set_nodelay(true).map_err(io)?; // small frames must leave immediately
    stream
        .set_read_timeout(Some(HANDSHAKE_TIMEOUT))
        .map_err(io)?;
    stream
        .set_write_timeout(Some(HANDSHAKE_TIMEOUT))
        .map_err(io)?;
    let url = format!("ws://{host}{path}");
    let config = WebSocketConfig::default()
        .write_buffer_size(0)
        .max_write_buffer_size(MAX_UNSENT);
    let (ws, _response) =
        tungstenite::client::client_with_config(url.as_str(), stream, Some(config))
            .map_err(|e| e.to_string())?;
    let socket = ws.get_ref();
    socket.set_read_timeout(None).map_err(io)?;
    socket.set_write_timeout(None).map_err(io)?;
    socket.set_nonblocking(true).map_err(io)?;
    Ok(ws)
}

fn is_would_block(e: &WsError) -> bool {
    matches!(e, WsError::Io(io) if io.kind() == io::ErrorKind::WouldBlock)
}

/// Write a frame. A full socket buffer is fine: tungstenite keeps the rest and `flush` finishes it.
fn send(ws: &mut WebSocket<TcpStream>, frame: &str) -> Result<(), WsError> {
    match ws.send(Message::text(frame)) {
        Err(e) if is_would_block(&e) => Ok(()),
        other => other,
    }
}

fn session(
    ws: &mut WebSocket<TcpStream>,
    rx: &Receiver<Cmd>,
    shared: &Shared,
    options: &Options,
    host: &str,
) -> Outcome {
    let keepalive = protocol::keepalive_frame();
    if send(ws, &keepalive).is_err() {
        return Outcome::Lost;
    }
    let mut last_keepalive = Instant::now();

    loop {
        // Wait for a command, but no longer than POLL so incoming data is read promptly.
        match rx.recv_timeout(POLL) {
            Ok(Cmd::Send(frame)) => {
                if send(ws, &frame).is_err() {
                    return Outcome::Lost;
                }
            }
            Ok(Cmd::SetHost(h)) => {
                if h.as_deref() != Some(host) {
                    return Outcome::HostChanged(h);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Outcome::Quit,
        }

        if last_keepalive.elapsed() >= options.keepalive {
            if send(ws, &keepalive).is_err() {
                return Outcome::Lost;
            }
            last_keepalive = Instant::now();
        }

        match ws.flush() {
            Ok(()) => {}
            Err(e) if is_would_block(&e) => {}
            Err(_) => return Outcome::Lost,
        }

        // Read a bounded burst so a flood of meter frames cannot starve outgoing commands.
        for _ in 0..64 {
            match ws.read() {
                Ok(Message::Text(text)) => {
                    let text = text.as_str();
                    if protocol::is_heartbeat(text) {
                        if send(ws, text).is_err() {
                            return Outcome::Lost;
                        }
                    } else {
                        remember(shared, text);
                    }
                }
                Ok(Message::Close(_)) => return Outcome::Lost,
                Ok(_) => {}
                Err(e) if is_would_block(&e) => break,
                Err(_) => return Outcome::Lost,
            }
        }
    }
}

/// Store any parameter updates in `text`. Most frames are meters and carry none, so the
/// lock is only taken when there is something to store.
fn remember(shared: &Shared, text: &str) {
    let mut updates = protocol::updates(text).peekable();
    if updates.peek().is_none() {
        return;
    }
    let mut values = shared.values.lock();
    for (path, value) in updates {
        match values.get_mut(path) {
            Some(slot) => *slot = value,
            None => {
                values.insert(path.to_owned(), value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ip_address() {
        // Scenario: Plain IP address
        assert_eq!(
            normalize_host("192.168.1.50").as_deref(),
            Some("192.168.1.50:80")
        );
    }

    #[test]
    fn pasted_url() {
        // Scenario: Pasted URL
        assert_eq!(
            normalize_host("http://10.0.0.5/").as_deref(),
            Some("10.0.0.5:80")
        );
    }

    #[test]
    fn explicit_port() {
        // Scenario: Explicit port
        assert_eq!(
            normalize_host("mixer.local:8080").as_deref(),
            Some("mixer.local:8080")
        );
    }

    #[test]
    fn empty_address() {
        // Scenario: Empty address
        assert_eq!(normalize_host(""), None);
        assert_eq!(normalize_host("   "), None);
        assert_eq!(normalize_host("http:///"), None);
    }
}
