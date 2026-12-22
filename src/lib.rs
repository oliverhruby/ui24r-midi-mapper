//! UI24R MIDI Mapper core: everything except the window.
//!
//! The behaviour of each module is specified in `openspec/specs/`.
//!
//! ```text
//! MIDI controller ─▶ midi ─▶ engine ─▶ mapping ─▶ link ─▶ Ui24R
//!                              │                    ▲
//!                              └──▶ window (ui)     └── mixer state
//! ```

pub mod config;
pub mod controller;
pub mod engine;
pub mod headless;
pub mod link;
pub mod mapping;
pub mod midi;
pub mod profile;
pub mod protocol;
