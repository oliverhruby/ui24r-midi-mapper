//! MIDI input: understanding messages and connecting to a controller.
//!
//! Spec: `openspec/specs/midi-input/spec.md`.

use midir::{Ignore, MidiInput, MidiInputConnection};
use serde::{Deserialize, Serialize};

/// Kind of control message a mapping listens to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Cc,
    Note,
}

/// Which physical control: message kind, MIDI channel (1-16) and number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Source {
    pub kind: Kind,
    pub channel: u8,
    pub number: u8,
}

impl Source {
    pub fn label(&self) -> String {
        match self.kind {
            Kind::Cc => format!("CC {}, channel {}", self.number, self.channel),
            Kind::Note => format!("Note {}, channel {}", self.number, self.channel),
        }
    }
}

/// A MIDI message the app cares about. Channels count from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiEvent {
    Cc { channel: u8, control: u8, value: u8 },
    NoteOn { channel: u8, note: u8, velocity: u8 },
}

impl MidiEvent {
    pub fn source(&self) -> Source {
        match *self {
            MidiEvent::Cc {
                channel, control, ..
            } => Source {
                kind: Kind::Cc,
                channel,
                number: control,
            },
            MidiEvent::NoteOn { channel, note, .. } => Source {
                kind: Kind::Note,
                channel,
                number: note,
            },
        }
    }

    /// The 0..=127 value: a CC's value or a note's velocity.
    pub fn value(&self) -> u8 {
        match *self {
            MidiEvent::Cc { value, .. } => value,
            MidiEvent::NoteOn { velocity, .. } => velocity,
        }
    }

    /// A button press: any Note On, or a CC of 64 or more.
    pub fn is_press(&self) -> bool {
        match *self {
            MidiEvent::Cc { value, .. } => value >= 64,
            MidiEvent::NoteOn { .. } => true,
        }
    }

    pub fn describe(&self) -> String {
        match *self {
            MidiEvent::Cc {
                channel,
                control,
                value,
            } => format!("CC {control}, channel {channel}, value {value}"),
            MidiEvent::NoteOn {
                channel,
                note,
                velocity,
            } => format!("Note {note}, channel {channel}, velocity {velocity}"),
        }
    }
}

/// Parse raw MIDI bytes. Returns `None` for anything but Control Change and Note On.
pub fn parse(bytes: &[u8]) -> Option<MidiEvent> {
    let status = *bytes.first()?;
    let channel = (status & 0x0F) + 1;
    match (status & 0xF0, bytes) {
        (0xB0, [_, control, value, ..]) => Some(MidiEvent::Cc {
            channel,
            control: *control,
            value: *value,
        }),
        (0x90, [_, note, velocity, ..]) if *velocity > 0 => Some(MidiEvent::NoteOn {
            channel,
            note: *note,
            velocity: *velocity,
        }),
        _ => None,
    }
}

/// A name for a port that survives restarts: Linux appends a changing `client:port` address.
pub fn stable_name(name: &str) -> String {
    match name.rsplit_once(' ') {
        Some((head, tail)) if is_alsa_address(tail) => head.to_string(),
        _ => name.to_string(),
    }
}

fn is_alsa_address(s: &str) -> bool {
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit());
    s.split_once(':')
        .is_some_and(|(a, b)| digits(a) && digits(b))
}

/// The first port that is a real controller (not the system's pass-through port).
pub fn pick_default(stable_names: &[String]) -> Option<String> {
    stable_names
        .iter()
        .find(|n| !n.to_lowercase().contains("through"))
        .cloned()
}

/// Names of the MIDI input ports as the system reports them.
pub fn list_ports() -> Vec<String> {
    let Ok(input) = MidiInput::new("UI24R MIDI Mapper (scan)") else {
        return Vec::new();
    };
    input
        .ports()
        .iter()
        .filter_map(|p| input.port_name(p).ok())
        .collect()
}

/// An open connection to a controller. Dropping it disconnects.
pub struct Connection {
    /// Stable name of the connected port.
    pub name: String,
    _inner: MidiInputConnection<()>,
}

/// Connect to the port whose stable name is `stable`, calling `handler` for each event
/// on the MIDI thread.
pub fn connect(
    stable: &str,
    mut handler: impl FnMut(MidiEvent) + Send + 'static,
) -> Result<Connection, String> {
    let mut input = MidiInput::new("UI24R MIDI Mapper").map_err(|e| e.to_string())?;
    input.ignore(Ignore::All);
    let port = input
        .ports()
        .into_iter()
        .find(|p| input.port_name(p).is_ok_and(|n| stable_name(&n) == stable))
        .ok_or_else(|| format!("{stable} is not connected"))?;
    let inner = input
        .connect(
            &port,
            "ui24r-midi-mapper-in",
            move |_timestamp, bytes, _| {
                if let Some(event) = parse(bytes) {
                    handler(event);
                }
            },
            (),
        )
        .map_err(|e| e.to_string())?;
    Ok(Connection {
        name: stable.to_string(),
        _inner: inner,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_change() {
        // Scenario: Control change
        assert_eq!(
            parse(&[0xB2, 0x07, 0x64]),
            Some(MidiEvent::Cc {
                channel: 3,
                control: 7,
                value: 100
            })
        );
    }

    #[test]
    fn note_on() {
        // Scenario: Note on
        assert_eq!(
            parse(&[0x90, 0x3C, 0x7F]),
            Some(MidiEvent::NoteOn {
                channel: 1,
                note: 60,
                velocity: 127
            })
        );
    }

    #[test]
    fn note_on_with_zero_velocity() {
        // Scenario: Note on with zero velocity
        assert_eq!(parse(&[0x90, 0x3C, 0x00]), None);
    }

    #[test]
    fn other_messages_are_ignored() {
        // Scenario: Other messages are ignored
        assert_eq!(parse(&[0xE0, 0x00, 0x40]), None); // pitch bend
        assert_eq!(parse(&[0xC0, 0x05]), None); // program change
        assert_eq!(parse(&[0xB0, 0x07]), None); // truncated
        assert_eq!(parse(&[]), None);
    }

    #[test]
    fn address_suffix_is_removed() {
        // Scenario: Address suffix is removed
        assert_eq!(
            stable_name("nanoKONTROL2 MIDI 1 24:0"),
            "nanoKONTROL2 MIDI 1"
        );
    }

    #[test]
    fn plain_name_is_kept() {
        // Scenario: Plain name is kept
        assert_eq!(stable_name("Launch Control XL"), "Launch Control XL");
        assert_eq!(stable_name("Port 2"), "Port 2");
    }

    #[test]
    fn first_real_controller_is_chosen() {
        // Scenario: First real controller is chosen
        let ports = vec![
            "Midi Through Port-0".to_string(),
            "nanoKONTROL2".to_string(),
        ];
        assert_eq!(pick_default(&ports), Some("nanoKONTROL2".to_string()));
    }

    #[test]
    fn only_the_system_port_exists() {
        // Scenario: Only the system port exists
        let ports = vec!["Midi Through Port-0".to_string()];
        assert_eq!(pick_default(&ports), None);
    }

    #[test]
    fn press_rules() {
        assert!(MidiEvent::NoteOn {
            channel: 1,
            note: 1,
            velocity: 1
        }
        .is_press());
        assert!(MidiEvent::Cc {
            channel: 1,
            control: 1,
            value: 64
        }
        .is_press());
        assert!(!MidiEvent::Cc {
            channel: 1,
            control: 1,
            value: 63
        }
        .is_press());
    }
}
