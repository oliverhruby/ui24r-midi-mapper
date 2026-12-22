//! End-to-end tests of the mixer link against a fake Ui24R (a local WebSocket server).
//! Spec: `openspec/specs/mixer-connection/spec.md`.

mod common;

use std::net::TcpListener;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use common::*;
use ui24r_midi_mapper::link::Status;

#[test]
fn primary_path_works() {
    // Scenario: Primary path works
    let mixer = FakeMixer::start(&["/socket.io/1/websocket"]);
    let link = link_to(&mixer.addr());
    connected(&link);
}

#[test]
fn falls_back_to_root_path() {
    // Scenario: Falls back to root path
    let mixer = FakeMixer::start(&["/"]);
    let link = link_to(&mixer.addr());
    connected(&link);
}

#[test]
fn keepalive_is_sent() {
    // Scenario: Keepalive is sent
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    mixer.expect_frame("3:::ALIVE");
    mixer.expect_frame("3:::ALIVE"); // and again, on the timer
}

#[test]
fn heartbeat_is_echoed() {
    // Scenario: Heartbeat is echoed
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    mixer.push.send(Push::Text("2::".into())).unwrap();
    mixer.expect_frame("2::");
}

#[test]
fn command_reaches_the_mixer() {
    // Scenario: Command reaches the mixer
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    assert!(link.send_set("i.0.mix", 0.5));
    mixer.expect_frame("3:::SETD^i.0.mix^0.5");
}

#[test]
fn own_command_is_remembered() {
    // Scenario: Own command is remembered
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    link.send_set("i.0.mix", 0.5);
    assert_eq!(link.value("i.0.mix"), Some(0.5));
}

#[test]
fn mixer_change_is_remembered() {
    // Scenario: Mixer change is remembered
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    mixer
        .push
        .send(Push::Text("3:::SETD^i.0.mute^1".into()))
        .unwrap();
    wait_until("the update to arrive", || {
        link.value("i.0.mute") == Some(1.0)
    });
}

#[test]
fn state_is_cleared_on_disconnect() {
    // Scenario: State is cleared on disconnect
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    link.send_set("i.0.mix", 0.5);
    assert_eq!(link.value("i.0.mix"), Some(0.5));
    mixer.push.send(Push::Close).unwrap();
    wait_until("the values to be forgotten", || {
        link.value("i.0.mix").is_none()
    });
}

#[test]
fn connection_drops() {
    // Scenario: Connection drops
    let mixer = FakeMixer::start(BOTH);
    let link = link_to(&mixer.addr());
    connected(&link);
    mixer.push.send(Push::Close).unwrap();
    wait_until("a second connection", || {
        mixer.connections.load(Ordering::SeqCst) >= 2 && link.status() == Status::Connected
    });
}

#[test]
fn mixer_starts_after_the_app() {
    // Scenario: Mixer starts after the app
    let reserved = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = reserved.local_addr().unwrap().port();
    drop(reserved); // nothing listens on this port yet
    let link = link_to(&format!("127.0.0.1:{port}"));
    thread::sleep(Duration::from_millis(300));
    assert_ne!(link.status(), Status::Connected);
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let _mixer = FakeMixer::start_on(listener, BOTH);
    connected(&link);
}

#[test]
fn command_while_disconnected_is_dropped() {
    // Scenario: Command while disconnected is dropped
    let reserved = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = reserved.local_addr().unwrap().port();
    drop(reserved);
    let link = link_to(&format!("127.0.0.1:{port}"));
    assert!(!link.send_set("i.0.mix", 0.5));
    assert_eq!(link.value("i.0.mix"), None);
}

#[test]
fn host_changed_while_connected() {
    // Scenario: Host changed while connected
    let a = FakeMixer::start(BOTH);
    let b = FakeMixer::start(BOTH);
    let link = link_to(&a.addr());
    connected(&link);
    link.set_host(&b.addr());
    wait_until("mixer B to be connected", || {
        b.connections.load(Ordering::SeqCst) == 1 && link.status() == Status::Connected
    });
    link.send_set("i.1.mix", 0.25);
    b.expect_frame("3:::SETD^i.1.mix^0.25");
}
