//! Running a profile with no window.
//!
//! Spec: `openspec/specs/headless/spec.md`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::config::Config;
use crate::controller::Controller;
use crate::engine::Engine;
use crate::link::{normalize_host, Notify, Status};

const SCAN_EVERY: Duration = Duration::from_millis(1500);
/// How often the stop request is checked when nothing else wakes the loop.
const IDLE_WAKE: Duration = Duration::from_millis(200);

/// Run `config` until `stop` is set. `log` receives one line per change.
pub fn run(
    name: &str,
    config: &Config,
    stop: &AtomicBool,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let Some(host) = normalize_host(&config.mixer_host) else {
        return Err(format!(
            "profile \"{name}\" has no mixer address. Open the app, enter it, and try again"
        ));
    };

    // Background threads wake this loop when something changes.
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let notify: Notify = Arc::new(move || {
        let _ = wake_tx.send(());
    });
    let (engine, events) = Engine::new(config, notify);
    let mut controller = Controller::new(Arc::clone(&engine));

    let count = config.mappings.len();
    log(&format!(
        "Profile \"{name}\": {count} mapping{}",
        if count == 1 { "" } else { "s" }
    ));
    if count == 0 {
        log("warning: this profile has no mappings, so nothing will happen");
    }

    let mut reporter = Reporter::default();
    let mut last_scan: Option<Instant> = None;
    while !stop.load(Ordering::Relaxed) {
        if last_scan.is_none_or(|t| t.elapsed() >= SCAN_EVERY) {
            controller.scan(config.midi_port.as_deref());
            last_scan = Some(Instant::now());
        }
        let connected = engine.link().status() == Status::Connected;
        for line in [
            reporter.controller(controller.connected(), config.midi_port.as_deref()),
            reporter.mixer(connected, &host),
        ]
        .into_iter()
        .flatten()
        {
            log(&line);
        }

        // Nobody shows MIDI events here; drop them so they don't pile up.
        while events.try_recv().is_ok() {}
        let _ = wake_rx.recv_timeout(IDLE_WAKE);
        while wake_rx.try_recv().is_ok() {}
    }
    log("Stopping");
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum MixerState {
    #[default]
    Unknown,
    Up,
    Down,
}

/// Turns states into lines, but only when something changed.
#[derive(Default)]
struct Reporter {
    controller_line: String,
    mixer: MixerState,
}

impl Reporter {
    fn controller(&mut self, connected: Option<&str>, wanted: Option<&str>) -> Option<String> {
        let line = match (connected, wanted) {
            (Some(name), _) => format!("Controller: connected to {name}"),
            (None, Some(name)) => format!("Controller: waiting for {name}"),
            (None, None) => "Controller: none found, waiting for one to be plugged in".to_string(),
        };
        (line != self.controller_line).then(|| {
            self.controller_line = line.clone();
            line
        })
    }

    fn mixer(&mut self, connected: bool, host: &str) -> Option<String> {
        let (next, line) = match (self.mixer, connected) {
            (MixerState::Up, true) | (MixerState::Down, false) => return None,
            (MixerState::Unknown, false) => {
                (MixerState::Down, format!("Mixer: connecting to {host}"))
            }
            (_, true) => (MixerState::Up, "Mixer: connected".to_string()),
            (MixerState::Up, false) => (
                MixerState::Down,
                "Mixer: connection lost, retrying".to_string(),
            ),
        };
        self.mixer = next;
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lost_connection_is_reported_once() {
        // Scenario: Lost connection is reported once
        let mut r = Reporter::default();
        let lines: Vec<String> = [false, false, true, true, false, false, false]
            .into_iter()
            .filter_map(|up| r.mixer(up, "10.0.0.2:80"))
            .collect();
        assert_eq!(
            lines,
            vec![
                "Mixer: connecting to 10.0.0.2:80",
                "Mixer: connected",
                "Mixer: connection lost, retrying",
            ]
        );
    }

    #[test]
    fn controller_lines_only_change_with_the_state() {
        let mut r = Reporter::default();
        assert!(r.controller(None, Some("A")).is_some());
        assert!(r.controller(None, Some("A")).is_none());
        assert_eq!(
            r.controller(Some("A"), Some("A")).as_deref(),
            Some("Controller: connected to A")
        );
    }
}
