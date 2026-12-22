//! Turning MIDI events into mixer commands, and learning new mappings.
//!
//! Spec: `openspec/specs/midi-mapping/spec.md`. Everything here is pure: no I/O, no threads.

use serde::{Deserialize, Serialize};

use crate::midi::{Kind, MidiEvent, Source};
use crate::protocol::{round3, Param, Strip, Target};

/// One controller control wired to one mixer parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapping {
    pub source: Source,
    pub target: Target,
}

/// A value to send to the mixer.
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub path: String,
    pub value: f32,
}

/// Work out what to send for `event`. `known` looks up the mixer's last known value of a path.
pub fn apply(
    mappings: &[Mapping],
    event: MidiEvent,
    known: &dyn Fn(&str) -> Option<f32>,
) -> Vec<Output> {
    let source = event.source();
    let mut out = Vec::new();
    for mapping in mappings.iter().filter(|m| m.source == source) {
        let path = mapping.target.path();
        let current = known(&path);
        let value = match mapping.target.param {
            Param::Fader | Param::Pan => round3(f32::from(event.value()) / 127.0),
            Param::Mute => {
                if !event.is_press() {
                    continue;
                }
                let muted = current.is_some_and(|v| v >= 0.5);
                if muted {
                    0.0
                } else {
                    1.0
                }
            }
        };
        if current == Some(value) {
            continue;
        }
        out.push(Output { path, value });
    }
    out
}

/// What happened when a control was learned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Learned {
    /// A new mapping was added at this index.
    Added(usize),
    /// The control was already mapped; this is the existing row.
    Existing(usize),
}

/// Add a mapping for `source` with a sensible default target, unless it already exists.
pub fn learn(mappings: &mut Vec<Mapping>, source: Source) -> Learned {
    if let Some(i) = mappings.iter().position(|m| m.source == source) {
        return Learned::Existing(i);
    }
    let target = default_target(source, mappings);
    mappings.push(Mapping { source, target });
    Learned::Added(mappings.len() - 1)
}

/// Faders and knobs go to the first free Input fader; buttons to the first free Input mute.
fn default_target(source: Source, existing: &[Mapping]) -> Target {
    let param = match source.kind {
        Kind::Cc => Param::Fader,
        Kind::Note => Param::Mute,
    };
    let free = (1..=Strip::Input.count())
        .find(|&n| {
            !existing
                .iter()
                .any(|m| m.target == Target::new(Strip::Input, n, param))
        })
        .unwrap_or(1);
    Target::new(Strip::Input, free, param)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cc(channel: u8, control: u8, value: u8) -> MidiEvent {
        MidiEvent::Cc {
            channel,
            control,
            value,
        }
    }

    fn source(kind: Kind, channel: u8, number: u8) -> Source {
        Source {
            kind,
            channel,
            number,
        }
    }

    fn fader_map(number: u8, input: u8) -> Mapping {
        Mapping {
            source: source(Kind::Cc, 1, number),
            target: Target::new(Strip::Input, input, Param::Fader),
        }
    }

    fn mute_map(source: Source, input: u8) -> Mapping {
        Mapping {
            source,
            target: Target::new(Strip::Input, input, Param::Mute),
        }
    }

    fn run(maps: &[Mapping], ev: MidiEvent, state: &[(&str, f32)]) -> Vec<Output> {
        let state: HashMap<String, f32> = state.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        apply(maps, ev, &|p| state.get(p).copied())
    }

    #[test]
    fn knob_at_minimum() {
        // Scenario: Knob at minimum
        let out = run(&[fader_map(7, 1)], cc(1, 7, 0), &[]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mix".into(),
                value: 0.0
            }]
        );
    }

    #[test]
    fn knob_at_maximum() {
        // Scenario: Knob at maximum
        let out = run(&[fader_map(7, 1)], cc(1, 7, 127), &[]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mix".into(),
                value: 1.0
            }]
        );
    }

    #[test]
    fn knob_at_mid_position() {
        // Scenario: Knob at mid position
        let out = run(&[fader_map(7, 1)], cc(1, 7, 64), &[]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mix".into(),
                value: 0.504
            }]
        );
    }

    #[test]
    fn press_mutes() {
        // Scenario: Press mutes
        let button = source(Kind::Note, 1, 36);
        let ev = MidiEvent::NoteOn {
            channel: 1,
            note: 36,
            velocity: 100,
        };
        let out = run(&[mute_map(button, 1)], ev, &[("i.0.mute", 0.0)]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mute".into(),
                value: 1.0
            }]
        );
    }

    #[test]
    fn press_unmutes() {
        // Scenario: Press unmutes
        let button = source(Kind::Note, 1, 36);
        let ev = MidiEvent::NoteOn {
            channel: 1,
            note: 36,
            velocity: 100,
        };
        let out = run(&[mute_map(button, 1)], ev, &[("i.0.mute", 1.0)]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mute".into(),
                value: 0.0
            }]
        );
    }

    #[test]
    fn release_is_ignored() {
        // Scenario: Release is ignored
        let button = source(Kind::Cc, 1, 32);
        let out = run(&[mute_map(button, 1)], cc(1, 32, 0), &[]);
        assert!(out.is_empty());
    }

    #[test]
    fn unknown_state_counts_as_unmuted() {
        // Scenario: Unknown state counts as unmuted
        let button = source(Kind::Cc, 1, 32);
        let out = run(&[mute_map(button, 1)], cc(1, 32, 127), &[]);
        assert_eq!(
            out,
            vec![Output {
                path: "i.0.mute".into(),
                value: 1.0
            }]
        );
    }

    #[test]
    fn same_number_on_another_channel() {
        // Scenario: Same number on another channel
        let out = run(&[fader_map(7, 1)], cc(2, 7, 64), &[]);
        assert!(out.is_empty());
    }

    #[test]
    fn unmapped_control() {
        // Scenario: Unmapped control
        let out = run(&[fader_map(7, 1)], cc(1, 8, 64), &[]);
        assert!(out.is_empty());
    }

    #[test]
    fn one_control_several_targets() {
        // Scenario: One control, several targets
        let out = run(&[fader_map(7, 1), fader_map(7, 2)], cc(1, 7, 127), &[]);
        let paths: Vec<_> = out.iter().map(|o| o.path.as_str()).collect();
        assert_eq!(paths, vec!["i.0.mix", "i.1.mix"]);
    }

    #[test]
    fn repeated_value_is_not_resent() {
        // Scenario: Repeated value is not resent
        let out = run(&[fader_map(7, 1)], cc(1, 7, 64), &[("i.0.mix", 0.504)]);
        assert!(out.is_empty());
    }

    #[test]
    fn first_fader_goes_to_input_1() {
        // Scenario: First fader goes to input 1
        let mut maps = Vec::new();
        let got = learn(&mut maps, source(Kind::Cc, 1, 7));
        assert_eq!(got, Learned::Added(0));
        assert_eq!(maps[0].target, Target::new(Strip::Input, 1, Param::Fader));
    }

    #[test]
    fn next_fader_goes_to_the_next_free_input() {
        // Scenario: Next fader goes to the next free input
        let mut maps = vec![fader_map(7, 1)];
        learn(&mut maps, source(Kind::Cc, 1, 8));
        assert_eq!(maps[1].target, Target::new(Strip::Input, 2, Param::Fader));
    }

    #[test]
    fn button_goes_to_a_mute() {
        // Scenario: Button goes to a mute
        let mut maps = Vec::new();
        learn(&mut maps, source(Kind::Note, 1, 36));
        assert_eq!(maps[0].target, Target::new(Strip::Input, 1, Param::Mute));
    }

    #[test]
    fn already_mapped_control_is_reused() {
        // Scenario: Already mapped control is reused
        let mut maps = vec![fader_map(7, 1)];
        let got = learn(&mut maps, source(Kind::Cc, 1, 7));
        assert_eq!(got, Learned::Existing(0));
        assert_eq!(maps.len(), 1);
    }
}
