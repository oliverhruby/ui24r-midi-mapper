//! Shared test helpers: a fake Ui24R mixer (a local WebSocket server).
#![allow(dead_code)]

use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::{accept_hdr, Message, WebSocket};
use ui24r_midi_mapper::link::{Link, Options, Status};

pub enum Push {
    Text(String),
    Close,
}

/// A stand-in for the mixer: accepts connections on chosen paths, records every text frame
/// it receives and sends whatever the test pushes.
pub struct FakeMixer {
    pub port: u16,
    pub received: mpsc::Receiver<String>,
    pub push: mpsc::Sender<Push>,
    pub connections: Arc<AtomicUsize>,
    pub stop: Arc<AtomicBool>,
}

impl FakeMixer {
    pub fn start(paths: &'static [&'static str]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        Self::start_on(listener, paths)
    }

    pub fn start_on(listener: TcpListener, paths: &'static [&'static str]) -> Self {
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let (received_tx, received) = mpsc::channel();
        let (push, push_rx) = mpsc::channel();
        let connections = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let (conns, halt) = (Arc::clone(&connections), Arc::clone(&stop));
        thread::spawn(move || {
            while !halt.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        stream.set_nonblocking(false).unwrap();
                        let accepted = accept_hdr(
                            stream,
                            |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
                                if paths.contains(&req.uri().path()) {
                                    Ok(resp)
                                } else {
                                    Err(tungstenite::http::Response::builder()
                                        .status(404)
                                        .body(None)
                                        .unwrap())
                                }
                            },
                        );
                        if let Ok(ws) = accepted {
                            conns.fetch_add(1, Ordering::SeqCst);
                            serve(ws, &received_tx, &push_rx, &halt);
                        }
                    }
                    Err(_) => thread::sleep(Duration::from_millis(5)),
                }
            }
        });
        FakeMixer {
            port,
            received,
            push,
            connections,
            stop,
        }
    }

    pub fn addr(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    /// Wait for an exact text frame from the app, skipping others (e.g. keepalives).
    pub fn expect_frame(&self, frame: &str) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            if let Ok(got) = self.received.recv_timeout(left) {
                if got == frame {
                    return;
                }
            }
        }
        panic!("the mixer never received {frame:?}");
    }
}

impl Drop for FakeMixer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn serve(
    mut ws: WebSocket<TcpStream>,
    received: &mpsc::Sender<String>,
    push: &mpsc::Receiver<Push>,
    halt: &AtomicBool,
) {
    ws.get_ref().set_nonblocking(true).unwrap();
    while !halt.load(Ordering::Relaxed) {
        match push.try_recv() {
            Ok(Push::Text(t)) => {
                let _ = ws.send(Message::text(t));
            }
            Ok(Push::Close) => {
                let _ = ws.close(None);
                let _ = ws.flush();
                return;
            }
            Err(_) => {}
        }
        match ws.read() {
            Ok(Message::Text(t)) => {
                let _ = received.send(t.as_str().to_string());
            }
            Ok(Message::Close(_)) => return,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(2));
            }
            Err(_) => return,
        }
    }
}

pub fn fast() -> Options {
    Options {
        retry: Duration::from_millis(50),
        keepalive: Duration::from_millis(100),
    }
}

pub fn link_to(addr: &str) -> Link {
    Link::spawn(addr, fast(), Arc::new(|| {}))
}

pub fn wait_until(what: &str, cond: impl Fn() -> bool) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if cond() {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out waiting for {what}");
}

pub fn connected(link: &Link) {
    wait_until("the link to connect", || link.status() == Status::Connected);
}

pub const BOTH: &[&str] = &["/socket.io/1/websocket", "/"];
