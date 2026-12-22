//! Wires MIDI events to the mixer.
//!
//! The MIDI thread calls [`Engine::handle`], which maps the event and writes the command to
//! the link in the same call. The window is only *told* about the event, so a slow redraw
//! can never delay a command (spec: `user-interface`, "Responsiveness").

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use parking_lot::RwLock;

use crate::config::Config;
use crate::link::{Link, Notify, Options};
use crate::mapping::{self, Mapping};
use crate::midi::MidiEvent;

pub struct Engine {
    mappings: RwLock<Vec<Mapping>>,
    learning: AtomicBool,
    link: Link,
    events: Sender<MidiEvent>,
    notify: Notify,
}

impl Engine {
    /// Start the mixer link and return the engine plus the stream of events for the window.
    pub fn new(config: &Config, notify: Notify) -> (Arc<Engine>, Receiver<MidiEvent>) {
        let (events, rx) = mpsc::channel();
        let engine = Engine {
            mappings: RwLock::new(config.mappings.clone()),
            learning: AtomicBool::new(false),
            link: Link::spawn(&config.mixer_host, Options::default(), Arc::clone(&notify)),
            events,
            notify,
        };
        (Arc::new(engine), rx)
    }

    pub fn link(&self) -> &Link {
        &self.link
    }

    pub fn set_mappings(&self, mappings: Vec<Mapping>) {
        *self.mappings.write() = mappings;
    }

    /// While learning, events are shown but do not move the mixer.
    pub fn set_learning(&self, learning: bool) {
        self.learning.store(learning, Ordering::Relaxed);
    }

    /// Called on the MIDI thread for every event.
    pub fn handle(&self, event: MidiEvent) {
        if !self.learning.load(Ordering::Relaxed) {
            let mappings = self.mappings.read();
            let outputs = mapping::apply(&mappings, event, &|path| self.link.value(path));
            for out in outputs {
                self.link.send_set(&out.path, out.value);
            }
        }
        let _ = self.events.send(event);
        (self.notify)();
    }
}
