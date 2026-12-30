//! Running a profile without a window, against a fake mixer.
//! Spec: `specs/headless.md`.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use common::*;
use parking_lot::Mutex;
use ui24r_midi_mapper::config::Config;
use ui24r_midi_mapper::headless;
use ui24r_midi_mapper::mapping::Mapping;
use ui24r_midi_mapper::midi::{Kind, Source};
use ui24r_midi_mapper::protocol::{Param, Strip, Target};

/// A controller name nothing on a test machine will match.
const ABSENT: &str = "Controller that is not plugged in";

struct Running {
    stop: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    handle: JoinHandle<Result<(), String>>,
}

impl Running {
    fn start(config: Config) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let lines = Arc::new(Mutex::new(Vec::new()));
        let handle = thread::spawn({
            let (stop, lines) = (Arc::clone(&stop), Arc::clone(&lines));
            move || {
                headless::run("show", &config, &stop, &mut |l| {
                    lines.lock().push(l.to_string())
                })
            }
        });
        Running {
            stop,
            lines,
            handle,
        }
    }

    fn wait_for_line(&self, wanted: &str) {
        wait_until(&format!("the line {wanted:?}"), || {
            self.lines.lock().iter().any(|l| l == wanted)
        });
    }

    fn stop(self) -> Result<(), String> {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.join().unwrap()
    }
}

fn profile_for(mixer: &FakeMixer, mappings: Vec<Mapping>) -> Config {
    Config {
        mixer_host: mixer.addr(),
        midi_port: Some(ABSENT.into()),
        mappings,
        ..Config::default()
    }
}

fn one_mapping() -> Vec<Mapping> {
    vec![Mapping {
        source: Source {
            kind: Kind::Cc,
            channel: 1,
            number: 7,
        },
        target: Target::new(Strip::Input, 1, Param::Fader),
        max_percent: 100,
    }]
}

#[test]
fn run_a_saved_profile() {
    // Scenario: Run a saved profile
    let mixer = FakeMixer::start(BOTH);
    let run = Running::start(profile_for(&mixer, one_mapping()));
    run.wait_for_line("Mixer: connected");
    assert_eq!(run.lines.lock()[0], "Profile \"show\": 1 mapping");
    run.stop().unwrap();
}

#[test]
fn mixer_connection_is_reported() {
    // Scenario: Mixer connection is reported
    let mixer = FakeMixer::start(BOTH);
    let run = Running::start(profile_for(&mixer, one_mapping()));
    run.wait_for_line("Mixer: connected");
    mixer.expect_frame("3:::ALIVE");
    run.stop().unwrap();
}

#[test]
fn waiting_controller_is_reported() {
    // Scenario: Waiting controller is reported
    let mixer = FakeMixer::start(BOTH);
    let run = Running::start(profile_for(&mixer, one_mapping()));
    run.wait_for_line(&format!("Controller: waiting for {ABSENT}"));
    run.stop().unwrap();
}

#[test]
fn profile_without_mappings_warns() {
    // Scenario: Profile without mappings warns
    let mixer = FakeMixer::start(BOTH);
    let run = Running::start(profile_for(&mixer, Vec::new()));
    wait_until("the warning", || {
        run.lines
            .lock()
            .iter()
            .any(|l| l.starts_with("warning:") && l.contains("no mappings"))
    });
    run.stop().unwrap();
}

#[test]
fn profile_without_a_mixer_address() {
    // Scenario: Profile without a mixer address
    let stop = AtomicBool::new(false);
    let err = headless::run("show", &Config::default(), &stop, &mut |_| {}).unwrap_err();
    assert!(err.contains("no mixer address"), "{err}");
    assert!(err.contains("show"), "{err}");
}

#[test]
fn stop_request_ends_the_run() {
    // Scenario: Stop request ends the run
    let mixer = FakeMixer::start(BOTH);
    let run = Running::start(profile_for(&mixer, one_mapping()));
    run.wait_for_line("Mixer: connected");
    let asked = Instant::now();
    assert_eq!(run.stop(), Ok(()));
    assert!(
        asked.elapsed() < Duration::from_secs(1),
        "took {:?}",
        asked.elapsed()
    );
}
