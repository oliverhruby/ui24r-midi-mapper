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

1. The GUI and headless run loop ask `src/controller.rs` to scan MIDI ports every 1.5
   seconds. The selected port decodes messages in `src/midi.rs` and calls the engine from
   the MIDI callback.
2. `src/engine.rs` emits each input event on its event channel and, unless learning or the
   post-learning settle period suppresses it, passes it through `src/mapping.rs`. Mapping
   uses the link's current value snapshot and returns commands without performing I/O.
3. The engine sends returned commands through a channel. `src/link.rs` owns the WebSocket
   on a background thread, handles keepalive and heartbeat frames, mirrors mixer updates,
   and reconnects after a connection loss. The socket's outgoing buffer is capped at
   16 KiB; the value snapshot is cleared on disconnect.
4. `src/protocol.rs` owns Ui24R paths, frame encoding, and update parsing. The UI and
   headless runner do not construct wire messages themselves.
5. In GUI mode, engine notifications request a repaint and MIDI events arrive on a
   separate channel. Tray callbacks enqueue actions for the UI loop rather than changing
   window state from an OS callback.

Configuration and profile boundaries are separate: `src/config.rs` parses, normalizes,
and atomically saves settings; `src/profile.rs` manages user profile names, files,
selection, legacy migration, and the bundled immutable controller-template catalog.
Templates are copied into user profiles; the saved profiles remain the only editable
configuration. MIDI port scans currently remain synchronous in the owning GUI or headless
loop.

## Design decisions

- GUI and headless modes use the same controller, engine, mapping, and link code so control
  behavior does not diverge between run modes.
- The MIDI callback computes mapping results and queues them; socket I/O stays on the link
  thread. The UI consumes events separately and cannot delay mixer writes.
- Persisted mappings contain configuration only. Pickup and CC press memory are transient;
  legacy mappings without a maximum default to 100%, and note mappings are normalized to
  mute targets when loaded.
- Curated controller templates ship with the executable and work offline. The UI copies
  their mappings into an ordinary user profile, retaining the current mixer address and
  selected MIDI port; templates themselves are not mutable profiles. A remote catalog is
  unnecessary until the maintenance burden or update cadence justifies it.
- Mixer feedback and locally issued values provide the state used for pickup and mute
  toggles. That snapshot is discarded when the connection drops rather than trusted across
  reconnects.
- Window close exits. Hiding is an explicit button action, and tray actions are marshalled
  onto the UI loop.
- Stereo-partner writes and a silence-based disconnect timeout are intentionally absent
  until the Ui24R behavior is verified; an incorrect assumption could change a live mix.

## Spec to implementation

Behavior requirements live in [`../specs/`](../specs/). This document records shared
architecture and rationale rather than duplicating those requirements. A separate design
note is worthwhile only when a distinct, substantial technical design needs more detail;
there is no benefit in creating one design file for every spec by default.

The primary implementation boundaries are:

| Spec | Implementation |
|---|---|
| MIDI input and mapping | `src/midi.rs`, `src/controller.rs`, `src/mapping.rs`, `src/engine.rs` |
| Mixer protocol and connection | `src/protocol.rs`, `src/link.rs` |
| Configuration and profiles | `src/config.rs`, `src/profile.rs` |
| Headless operation | `src/headless.rs`, `src/main.rs` |
| User interface and tray | `src/ui.rs`, `src/tray.rs` |

Automated scenario markers are checked by `tests/spec_coverage.rs`; GUI and hardware-only
behavior is marked `[manual]` in the relevant spec.
