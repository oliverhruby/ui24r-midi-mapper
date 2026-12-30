//! The whole path from a MIDI event to the mixer, with a fake mixer and no hardware.
//! Spec: `specs/midi-mapping.md`.

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::*;
use ui24r_midi_mapper::config::Config;
use ui24r_midi_mapper::engine::Engine;
use ui24r_midi_mapper::link::Status;
use ui24r_midi_mapper::mapping::Mapping;
use ui24r_midi_mapper::midi::{Kind, MidiEvent, Source};
use ui24r_midi_mapper::protocol::{Param, Strip, Target};

fn setup(
    mappings: Vec<Mapping>,
    mixer: &FakeMixer,
) -> (Arc<Engine>, std::sync::mpsc::Receiver<MidiEvent>) {
    let config = Config {
        mixer_host: mixer.addr(),
        mappings,
        ..Config::default()
    };
    let (engine, events) = Engine::new(&config, Arc::new(|| {}));
    wait_until("the mixer link", || {
        engine.link().status() == Status::Connected
    });
    (engine, events)
}

fn fader_on_cc7() -> Mapping {
    Mapping {
        source: Source {
            kind: Kind::Cc,
            channel: 1,
            number: 7,
        },
        target: Target::new(Strip::Input, 1, Param::Fader),
        max_percent: 100,
    }
}

#[test]
fn fader_move_reaches_the_mixer() {
    // Scenario: Fader move reaches the mixer
    let mixer = FakeMixer::start(BOTH);
    let (engine, _events) = setup(vec![fader_on_cc7()], &mixer);
    engine.handle(MidiEvent::Cc {
        channel: 1,
        control: 7,
        value: 127,
    });
    mixer.expect_frame("3:::SETD^i.0.mix^1");
}

#[test]
fn mute_button_follows_the_mixer() {
    // Scenario: Mute button follows the mixer
    let mixer = FakeMixer::start(BOTH);
    let button = Mapping {
        source: Source {
            kind: Kind::Note,
            channel: 1,
            number: 36,
        },
        target: Target::new(Strip::Input, 1, Param::Mute),
        max_percent: 100,
    };
    let (engine, _events) = setup(vec![button], &mixer);
    mixer
        .push
        .send(Push::Text("3:::SETD^i.0.mute^1".into()))
        .unwrap();
    wait_until("the mute state", || {
        engine.link().value("i.0.mute") == Some(1.0)
    });
    engine.handle(MidiEvent::NoteOn {
        channel: 1,
        note: 36,
        velocity: 100,
    });
    mixer.expect_frame("3:::SETD^i.0.mute^0");
}

#[test]
fn learning_does_not_move_the_mixer() {
    // Scenario: Learning does not move the mixer
    let mixer = FakeMixer::start(BOTH);
    let (engine, events) = setup(vec![fader_on_cc7()], &mixer);
    engine.set_learning(true);
    let ev = MidiEvent::Cc {
        channel: 1,
        control: 7,
        value: 127,
    };
    engine.handle(ev);
    assert_eq!(events.recv_timeout(Duration::from_secs(1)), Ok(ev));

    // Let the learned movement settle before testing the next control move.
    engine.set_learning(false);
    std::thread::sleep(Duration::from_millis(700));
    engine.handle(MidiEvent::Cc {
        channel: 1,
        control: 7,
        value: 0,
    });
    mixer.expect_frame("3:::SETD^i.0.mix^0");
    assert_eq!(engine.link().value("i.0.mix"), Some(0.0));
}

#[test]
fn learning_movement_does_not_move_the_mixer() {
    // Scenario: The learning movement does not move the mixer
    let mixer = FakeMixer::start(BOTH);
    let (engine, _events) = setup(vec![fader_on_cc7()], &mixer);
    let event = |value| MidiEvent::Cc {
        channel: 1,
        control: 7,
        value,
    };
    engine.set_learning(true);
    engine.handle(event(10));
    engine.set_learning(false);
    engine.handle(event(20));
    assert_eq!(engine.link().value("i.0.mix"), None);
    std::thread::sleep(Duration::from_millis(700));
    engine.handle(event(127));
    mixer.expect_frame("3:::SETD^i.0.mix^1");
}
