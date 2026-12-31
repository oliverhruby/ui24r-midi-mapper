//! Keeping connected to the right MIDI controller as it is plugged in and out.
//!
//! Spec: `specs/midi-input.md` ("Controller connection").

use std::sync::Arc;

use crate::engine::Engine;
use crate::midi;

/// What to do after looking at the ports.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub disconnect: bool,
    pub connect: Option<String>,
}

/// Decide from stable port names. A chosen controller is never swapped for another one;
/// the default applies only when nothing was chosen.
pub fn decide(ports: &[String], wanted: Option<&str>, connected: Option<&str>) -> Plan {
    let still_there = connected.filter(|c| ports.iter().any(|p| p == c));
    let connect = if still_there.is_some() {
        None
    } else {
        match wanted {
            Some(w) => ports.iter().find(|p| *p == w).cloned(),
            None => midi::pick_default(ports),
        }
    };
    Plan {
        disconnect: connected.is_some() && still_there.is_none(),
        connect,
    }
}

/// The open MIDI connection, wired to the engine.
pub struct Controller {
    engine: Arc<Engine>,
    connection: Option<midi::Connection>,
    ports: Vec<String>,
}

impl Controller {
    pub fn new(engine: Arc<Engine>) -> Self {
        Self {
            engine,
            connection: None,
            ports: Vec::new(),
        }
    }

    /// Port names as the system reports them, from the last scan.
    pub fn ports(&self) -> &[String] {
        &self.ports
    }

    /// Stable name of the connected controller.
    pub fn connected(&self) -> Option<&str> {
        self.connection.as_ref().map(|c| c.name.as_str())
    }

    pub fn disconnect(&mut self) {
        self.connection = None;
    }

    /// Connect to the controller with this stable name, replacing any current connection.
    pub fn select(&mut self, stable: &str) -> Result<(), String> {
        self.connection = None; // release the old port first
        self.engine.forget_controls();
        let engine = Arc::clone(&self.engine);
        self.connection = Some(midi::connect(stable, move |event| engine.handle(event))?);
        Ok(())
    }

    /// Look at the ports again: drop an unplugged controller, connect the wanted one if present.
    pub fn scan(&mut self, wanted: Option<&str>) {
        self.ports = midi::list_ports();
        let stable: Vec<String> = self.ports.iter().map(|p| midi::stable_name(p)).collect();
        let plan = decide(&stable, wanted, self.connected());
        if plan.disconnect {
            self.connection = None;
        }
        if let Some(name) = plan.connect {
            let _ = self.select(&name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn unplugged_controller_is_dropped() {
        // Scenario: Unplugged controller is dropped
        let plan = decide(&ports(&[]), Some("A"), Some("A"));
        assert!(plan.disconnect);
        assert_eq!(plan.connect, None);
    }

    #[test]
    fn saved_controller_returns() {
        // Scenario: Saved controller returns
        let plan = decide(&ports(&["A"]), Some("A"), None);
        assert!(!plan.disconnect);
        assert_eq!(plan.connect.as_deref(), Some("A"));
    }

    #[test]
    fn missing_saved_controller_is_waited_for() {
        // Scenario: Missing saved controller is waited for
        let plan = decide(&ports(&["B"]), Some("A"), None);
        assert_eq!(
            plan,
            Plan {
                disconnect: false,
                connect: None
            }
        );
    }

    #[test]
    fn default_is_used_only_when_nothing_was_chosen() {
        // Scenario: Default is used only when nothing was chosen
        let plan = decide(&ports(&["Midi Through Port-0", "B"]), None, None);
        assert_eq!(plan.connect.as_deref(), Some("B"));
    }

    #[test]
    fn connected_controller_is_kept() {
        // Scenario: Connected controller is kept
        let plan = decide(&ports(&["A", "B"]), Some("A"), Some("A"));
        assert_eq!(
            plan,
            Plan {
                disconnect: false,
                connect: None
            }
        );
    }
}
