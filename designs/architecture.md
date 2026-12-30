# Architecture

The GUI and headless runner share one core: controller input becomes Ui24R commands,
while mixer state is mirrored back for feedback and safe control.

## Runtime paths

- `src/main.rs` selects the GUI, a headless profile run, or profile listing.
- The GUI in `src/ui.rs` owns presentation and profile editing. It creates the engine and
  controller; `src/tray.rs` handles native tray events. Closing exits; **Minimize to tray**
  is the explicit hide action.
- `src/headless.rs` runs the same engine and controller without a window and reports
  connection changes until stopped.

## Event and state flow

1. `src/controller.rs` opens a selected MIDI port. `src/midi.rs` decodes input into
   `MidiEvent` values.
2. `src/engine.rs` handles each event on the MIDI callback thread. While learning, events
   are reported to the UI but do not reach the mixer. After learning, that source stays
   suppressed until 600 ms of inactivity.
3. `src/mapping.rs` selects matching mappings, applies pickup and per-mapping limits to
   continuous controls, and turns button presses into mute toggles. Its state is kept
   separately from persisted mappings.
4. `src/link.rs` owns the WebSocket on a background thread. The engine queues commands;
   the link tracks mixer values, echoes protocol heartbeats, and reconnects after link
   loss. Its outgoing WebSocket buffer is capped at 16 KiB.
5. `src/protocol.rs` is the only layer that knows Ui24R wire paths and frame syntax.

Configuration and profile boundaries are separate: `src/config.rs` parses, normalizes,
and saves settings; `src/profile.rs` manages profile names, files, selection, and legacy
migration. Note mappings are normalized to mute targets when settings are loaded.

## Safety and verification

The mixer is changed only through mapping outputs sent by the link. Notes cannot drive
fader or pan targets; fader and pan controls wait for pickup when mixer state is known.
Protocol behaviors that could alter a live mix, such as stereo-partner writes or a
silence-based disconnect timeout, are not inferred without verified Ui24R behavior.

Behavior requirements live in [`../specs/`](../specs/). The main implementation map is:

| Spec | Implementation |
|---|---|
| MIDI input and mapping | `src/midi.rs`, `src/controller.rs`, `src/mapping.rs`, `src/engine.rs` |
| Mixer protocol and connection | `src/protocol.rs`, `src/link.rs` |
| Configuration and profiles | `src/config.rs`, `src/profile.rs` |
| Headless operation | `src/headless.rs`, `src/main.rs` |
| User interface and tray | `src/ui.rs`, `src/tray.rs` |

Automated scenario markers are checked by `tests/spec_coverage.rs`; GUI and hardware-only
behavior is marked `[manual]` in the relevant spec.
