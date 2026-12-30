//! Wires MIDI events to the mixer.
//!
//! The MIDI thread calls [`Engine::handle`], which maps the event and writes the command to
//! the link in the same call. The window is only *told* about the event, so a slow redraw
//! can never delay a command (spec: `user-interface`, "Responsiveness").

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};

use crate::config::Config;
use crate::link::{Link, Notify, Options};
use crate::mapping::{self, Mapping, Memory};
use crate::midi::MidiEvent;

const SETTLE: Duration = Duration::from_millis(600);

pub struct Engine {
    mappings: RwLock<Vec<Mapping>>,
    learning: AtomicBool,
    memory: Mutex<Memory>,
    settling: Mutex<HashMap<crate::midi::Source, Instant>>,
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
            memory: Mutex::new(Memory::default()),
            settling: Mutex::new(HashMap::new()),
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
        self.forget_controls();
    }

    pub fn forget_controls(&self) {
        *self.memory.lock() = Memory::default();
    }

    /// While learning, events are shown but do not move the mixer.
    pub fn set_learning(&self, learning: bool) {
        self.learning.store(learning, Ordering::Relaxed);
    }

    fn still_settling(&self, source: crate::midi::Source) -> bool {
        let mut settling = self.settling.lock();
        let Some(last) = settling.get_mut(&source) else {
            return false;
        };
        if last.elapsed() < SETTLE {
            *last = Instant::now();
            return true;
        }
        settling.remove(&source);
        false
    }

    /// Called on the MIDI thread for every event.
    pub fn handle(&self, event: MidiEvent) {
        let learning = self.learning.load(Ordering::Relaxed);
        if learning {
            self.settling.lock().insert(event.source(), Instant::now());
        } else if !self.still_settling(event.source()) {
            let mappings = self.mappings.read();
            let mut memory = self.memory.lock();
            let outputs =
                mapping::apply(&mappings, event, &mut memory, &|path| self.link.value(path));
            for out in outputs {
                self.link.send_set(&out.path, out.value);
            }
        }
        let _ = self.events.send(event);
        (self.notify)();
    }
}
