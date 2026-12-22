//! Wire format of the Soundcraft Ui24R WebSocket protocol, and what can be addressed on it.
//!
//! Spec: `openspec/specs/mixer-protocol/spec.md`.

use serde::{Deserialize, Serialize};

/// Text frames to and from the mixer carry this prefix.
const FRAME_PREFIX: &str = "3:::";
/// Heartbeat frames start with this and must be echoed back.
const HEARTBEAT_PREFIX: &str = "2::";

/// A kind of mixer strip that can be controlled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strip {
    Input,
    Line,
    Player,
    Fx,
    Sub,
    Aux,
    Vca,
    Master,
}

impl Strip {
    pub const ALL: [Strip; 8] = [
        Strip::Input,
        Strip::Line,
        Strip::Player,
        Strip::Fx,
        Strip::Sub,
        Strip::Aux,
        Strip::Vca,
        Strip::Master,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Strip::Input => "Input",
            Strip::Line => "Line in",
            Strip::Player => "Player",
            Strip::Fx => "FX return",
            Strip::Sub => "Subgroup",
            Strip::Aux => "Aux",
            Strip::Vca => "VCA",
            Strip::Master => "Master",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Strip::Input => "i",
            Strip::Line => "l",
            Strip::Player => "p",
            Strip::Fx => "f",
            Strip::Sub => "s",
            Strip::Aux => "a",
            Strip::Vca => "v",
            Strip::Master => "m",
        }
    }

    /// How many strips of this kind a Ui24R has.
    pub fn count(self) -> u8 {
        match self {
            Strip::Input => 24,
            Strip::Line => 2,
            Strip::Player => 2,
            Strip::Fx => 4,
            Strip::Sub => 6,
            Strip::Aux => 10,
            Strip::Vca => 6,
            Strip::Master => 1,
        }
    }
}

/// What to control on a strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Param {
    Fader,
    Pan,
    Mute,
}

impl Param {
    pub const ALL: [Param; 3] = [Param::Fader, Param::Pan, Param::Mute];

    pub fn label(self) -> &'static str {
        match self {
            Param::Fader => "Fader",
            Param::Pan => "Pan",
            Param::Mute => "Mute",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Param::Fader => "mix",
            Param::Pan => "pan",
            Param::Mute => "mute",
        }
    }
}

/// One controllable parameter, e.g. "Input 3 fader". Numbers count from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Target {
    pub strip: Strip,
    pub number: u8,
    pub param: Param,
}

impl Target {
    pub fn new(strip: Strip, number: u8, param: Param) -> Self {
        Self {
            strip,
            number,
            param,
        }
        .normalized()
    }

    /// Force the target to something a Ui24R really has.
    pub fn normalized(mut self) -> Self {
        self.number = self.number.clamp(1, self.strip.count());
        if self.strip == Strip::Master && self.param == Param::Mute {
            self.param = Param::Fader;
        }
        self
    }

    /// Whether this parameter can be chosen for the strip.
    pub fn allows(strip: Strip, param: Param) -> bool {
        !(strip == Strip::Master && param == Param::Mute)
    }

    /// The parameter path on the wire, e.g. `i.0.mix`.
    pub fn path(&self) -> String {
        if self.strip == Strip::Master {
            format!("m.{}", self.param.suffix())
        } else {
            format!(
                "{}.{}.{}",
                self.strip.prefix(),
                self.number - 1,
                self.param.suffix()
            )
        }
    }
}

/// Round to the three decimals the mixer works with.
pub fn round3(value: f32) -> f32 {
    (value * 1000.0).round() / 1000.0
}

/// Format a value for the wire: three decimals, no trailing zeros.
pub fn format_value(value: f32) -> String {
    let rounded = round3(value);
    if rounded == 0.0 {
        "0".to_string() // never "-0"
    } else {
        rounded.to_string()
    }
}

pub fn frame(command: &str) -> String {
    format!("{FRAME_PREFIX}{command}")
}

pub fn keepalive_frame() -> String {
    frame("ALIVE")
}

/// The frame that sets `path` to `value`.
pub fn set_frame(path: &str, value: f32) -> String {
    frame(&format!("SETD^{path}^{}", format_value(value)))
}

pub fn is_heartbeat(raw: &str) -> bool {
    raw.starts_with(HEARTBEAT_PREFIX)
}

/// The `(path, value)` updates carried by an incoming frame. Everything else is skipped.
pub fn updates(raw: &str) -> impl Iterator<Item = (&str, f32)> + '_ {
    raw.strip_prefix(FRAME_PREFIX)
        .unwrap_or("")
        .lines()
        .filter_map(parse_setd)
}

fn parse_setd(line: &str) -> Option<(&str, f32)> {
    let rest = line.strip_prefix("SETD^")?;
    let (path, value) = rest.split_once('^')?;
    Some((path, value.trim().parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_an_input_fader() {
        // Scenario: Set an input fader
        let t = Target::new(Strip::Input, 1, Param::Fader);
        assert_eq!(set_frame(&t.path(), 0.5), "3:::SETD^i.0.mix^0.5");
    }

    #[test]
    fn set_a_mute() {
        // Scenario: Set a mute
        let t = Target::new(Strip::Aux, 2, Param::Mute);
        assert_eq!(set_frame(&t.path(), 1.0), "3:::SETD^a.1.mute^1");
    }

    #[test]
    fn master_has_no_channel_number() {
        // Scenario: Master has no channel number
        let t = Target::new(Strip::Master, 1, Param::Fader);
        assert_eq!(set_frame(&t.path(), 0.75), "3:::SETD^m.mix^0.75");
    }

    #[test]
    fn last_input_channel() {
        // Scenario: Last input channel
        assert_eq!(Target::new(Strip::Input, 24, Param::Pan).path(), "i.23.pan");
    }

    #[test]
    fn whole_numbers_have_no_decimals() {
        // Scenario: Whole numbers have no decimals
        assert_eq!(format_value(1.0), "1");
        assert_eq!(format_value(0.0), "0");
        assert_eq!(format_value(-0.0001), "0");
    }

    #[test]
    fn long_values_are_rounded() {
        // Scenario: Long values are rounded
        assert_eq!(format_value(0.33333), "0.333");
    }

    #[test]
    fn channel_number_is_clamped() {
        // Scenario: Channel number is clamped
        let t = Target {
            strip: Strip::Input,
            number: 99,
            param: Param::Fader,
        };
        assert_eq!(t.normalized().number, 24);
        let zero = Target { number: 0, ..t };
        assert_eq!(zero.normalized().number, 1);
    }

    #[test]
    fn master_cannot_be_muted() {
        // Scenario: Master cannot be muted
        let t = Target {
            strip: Strip::Master,
            number: 1,
            param: Param::Mute,
        };
        assert_eq!(t.normalized().param, Param::Fader);
        assert!(!Target::allows(Strip::Master, Param::Mute));
    }

    #[test]
    fn single_update() {
        // Scenario: Single update
        let got: Vec<_> = updates("3:::SETD^i.0.mute^1").collect();
        assert_eq!(got, vec![("i.0.mute", 1.0)]);
    }

    #[test]
    fn several_updates_in_one_frame() {
        // Scenario: Several updates in one frame
        let got: Vec<_> = updates("3:::SETD^i.0.mute^1\nSETD^i.1.mix^0.5").collect();
        assert_eq!(got, vec![("i.0.mute", 1.0), ("i.1.mix", 0.5)]);
    }

    #[test]
    fn meters_and_text_are_ignored() {
        // Scenario: Meters and text are ignored
        assert_eq!(updates("3:::VU2^AAAA").count(), 0);
        assert_eq!(updates("3:::RTA^AAAA").count(), 0);
        assert_eq!(updates("3:::SETS^i.0.name^Kick").count(), 0);
        assert_eq!(updates("2::").count(), 0);
    }

    #[test]
    fn heartbeat_is_recognised() {
        assert!(is_heartbeat("2::"));
        assert!(!is_heartbeat("3:::ALIVE"));
    }
}
