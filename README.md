# UI24R MIDI Mapper

[![CI](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/ci.yml/badge.svg)](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/ci.yml)
[![Security](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/security.yml/badge.svg)](https://github.com/oliverhruby/ui24r-midi-mapper/actions/workflows/security.yml)

Control a **Soundcraft Ui24R** from any MIDI controller. Plug in, type the mixer's IP
address, move a fader. That's the whole setup.

> Unofficial. Not affiliated with Soundcraft or Harman. See [Status](#status) before using it live.

## Use it

1. Start the app and enter your mixer's IP address.
2. Pick your MIDI controller (a single connected one is chosen for you).
3. Click **Learn** and move a fader or press a button. A row appears with a sensible default
   target: faders go to the next free Input fader, buttons to the next free Input mute.
4. Change the target in the row if you want something else. Everything saves itself.

Faders and knobs can drive **Fader** or **Pan** on inputs, line in, player, FX returns,
subgroups, aux masters, VCAs and Master. Buttons toggle **Mute**, following the mixer's real
state, so a mute changed on the mixer itself stays in sync.

The app reconnects on its own when the mixer or the controller goes away and comes back.

## Profiles

A profile is a complete setup: mixer address, controller and mappings. Keep one per venue or
band. The window has a **Profile** row at the top: pick one to switch, **Save as…** to copy the
current setup into a new profile, **Delete** to remove one. The app opens with the profile you
used last. Profiles are plain JSON files, so you can copy them between computers.

## Headless (Raspberry Pi, no screen)

```sh
ui24r-midi-mapper profiles            # list saved profiles; * marks the last used one
ui24r-midi-mapper run stage           # run the "stage" profile with no window
ui24r-midi-mapper run                 # run the profile used last
```

It prints one line when something changes, and nothing else:

```
Profile "stage": 12 mappings
Controller: connected to nanoKONTROL2 MIDI 1
Mixer: connected
Mixer: connection lost, retrying
```

Stop it with Ctrl-C. If it can't start (unknown profile, no mixer address, damaged file) it
prints a single `error:` line and exits with status 1.

Set mappings up in the window on your own computer, then copy the profile file to the Pi's
`~/.config/ui24r-midi-mapper/profiles/`. To keep settings somewhere else, set
`UI24R_CONFIG_DIR`.

To start it with the Pi, save this as `/etc/systemd/system/ui24r-midi-mapper.service`,
adjust the paths and user, then run `sudo systemctl enable --now ui24r-midi-mapper`:

```ini
[Unit]
Description=UI24R MIDI Mapper
After=network-online.target
Wants=network-online.target

[Service]
User=pi
ExecStart=/usr/local/bin/ui24r-midi-mapper run stage
Restart=on-failure
RestartSec=3

[Install]
WantedBy=multi-user.target
```

Check logs with `journalctl -u ui24r-midi-mapper -f`. The service file is an example and has
not been tried on a Pi.

## Install

Download a ready-made build from the [Releases](https://github.com/oliverhruby/ui24r-midi-mapper/releases) page:
Windows x64 (portable `.zip`, plus an `.msi` installer once it lands in releases) or `.tar.gz`
archives for Linux x64 or arm64 (Raspberry Pi 4/5 with 64-bit OS) and macOS Intel or Apple
silicon. Every release includes `SHA256SUMS` and build provenance attestations; see
[Verify your download](#verify-your-download).

Windows files are signed through SignPath Foundation once approved. Until then they are
unsigned, so Windows SmartScreen will show “Unknown publisher” on first launch — click
**More info → Run anyway**. Verify the download against `SHA256SUMS` from the same release
before running.

To build from source you need [Rust](https://rustup.rs) (stable).

```sh
cargo run --release
```

On Linux, install the ALSA headers first: `sudo apt install libasound2-dev`.
Settings live in the `ui24r-midi-mapper` folder of your user configuration directory
(for example `~/.config/ui24r-midi-mapper/` on Linux), one file per profile in `profiles/`.
Settings saved by an earlier version are kept as the `default` profile.

## Verify your download

Download the release archive and `SHA256SUMS` from the same release, then check the hash
against the line for your file.

On Windows, in PowerShell, from the folder holding both files:

```powershell
Get-FileHash .\ui24r-midi-mapper-v0.1.0-windows-x86_64.zip -Algorithm SHA256
```

Compare the `Hash` value with the checksum in `SHA256SUMS`. On Linux or macOS:

```sh
sha256sum -c SHA256SUMS
```

On macOS use `shasum -a 256 -c SHA256SUMS` if `sha256sum` is unavailable.

You can also verify GitHub's build provenance attestation for any release file with the
[GitHub CLI](https://cli.github.com):

```sh
gh attestation verify --owner oliverhruby <file>
```

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)

- Committers and reviewers: Oliver Hruby (`@oliverhruby`, repository owner)
- Approvers: Oliver Hruby (`@oliverhruby`)

This is a solo maintainer project. Binaries are built from source in GitHub Actions, and
each release requires manual approval by the maintainer before signing.

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. It only connects to the mixer address you enter and the MIDI devices you select.

## How it works

```mermaid
flowchart LR
    MIDI["MIDI controller"] --> MIDIparse["MIDI parsing"]
    MIDIparse --> Engine["Mapping engine"]
    Engine --> Link["Mixer link"]
    Link -.-> Mixer["Ui24R mixer WebSocket :80"]
    Engine -.-> Window["App window"]
    Window -.-> Link
    Link -.-> State["Last known mixer state"]
    Engine -.-> Learn["Learn mode no mixer traffic"]
```

The Ui24R is controlled over a WebSocket on port 80, the same channel its own web page
uses. A MIDI event is mapped and written to the socket on the MIDI thread, so redrawing
the window never delays a fader. While **Learn mode** is on, moved controls are recorded
as mappings but nothing is sent to the mixer.

## Screenshots

No screenshots yet — contributions welcome. To add one, run the app, capture the window,
and place it under `docs/screenshots/`. A placeholder layout:

```
┌─────────────────────────────────────────────────────┐
│  UI24R MIDI Mapper                 [●] Mixer: 192.168.1.50 │
├─────────────────────────────────────────────────────┤
│  Mapping                              Target        │
│  ─────                              ──────        │
│  CC 7, ch 1                         Input 1 Fader   │
│  Note 36, ch 1                      Input 1 Mute    │
│  CC 10, ch 1                        Input 2 Pan     │
├─────────────────────────────────────────────────────┤
│  [Learn]                                         ● Mixer: connected   │
└─────────────────────────────────────────────────────┘
```

## Mapping rules

These rules come from `specs/midi-mapping.md` and are enforced by the mapping engine (each has an automated test):

### Faders and knobs (CC)
- Values are scaled from the controller's `0..127` to the mixer's `0..1`.
- CC `0` → mixer `0`, CC `127` → mixer `1`, CC `64` → mixer `0.504`.
- A value equal to the mixer's last known value is **not** re-sent (no redundant commands).

### Mute buttons
- A press is a Note On, or a CC value of `64` or more.
- Pressing flips the channel's last known mute state: unmuted → `1`, muted → `0`.
- Releases (CC below `64`) are ignored.
- If nothing is known about the channel, it counts as unmuted.

### Matching
- A mapping reacts only to its own message type, MIDI channel, and number.
- CC `7` on channel `1` does **not** match CC `7` on channel `2`.
- Unmapped controls do nothing.
- One control can map to several targets; all receive a command.

### Learn mode
- Move a control to map it: a CC goes to the first unmapped Input fader; a note goes to the first unmapped Input mute.
- A control already mapped is **reused**, not duplicated.
- While learning, nothing is sent to the mixer — the window is still told about the event.

| Path | Purpose |
|---|---|
| `specs/` | **The specs.** What the app does, as requirements and scenarios |
| `src/protocol.rs` | Wire format and the list of controllable parameters |
| `src/midi.rs` | MIDI parsing and controller selection |
| `src/mapping.rs` | Mapping rules and Learn (pure functions) |
| `src/link.rs` | Mixer connection thread |
| `src/engine.rs` | Connects the pieces above |
| `src/controller.rs` | Keeps the right MIDI controller connected as it is plugged in and out |
| `src/config.rs` | Reading and writing one settings file |
| `src/profile.rs` | Named profiles, last used, settings folder |
| `src/headless.rs` | The `run` command without a window |
| `src/ui.rs` | The window |
| `src/main.rs` | Command line: window, `run`, `profiles` |
| `tests/` | End-to-end tests against a fake mixer, plus the spec check |

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for the pull request and release process, and
[SECURITY.md](SECURITY.md) to report a vulnerability.

This project is spec-driven. To change behaviour:

1. Edit the matching `specs/<capability>/spec.md` (see [`specs/README.md`](specs/README.md)).
2. Add a test for each new scenario, marked `// Scenario: <exact name>`.
3. Make it pass.

```sh
cargo test          # unit tests, fake-mixer tests, and the spec check
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

`cargo test` fails if a scenario has no test, or a test names a scenario that doesn't exist.
No hardware is needed: `tests/common` contains a fake mixer.

## Status

The protocol is not officially published. It was taken from two open-source clients,
[`soundcraft-ui`](https://github.com/fmalcher/soundcraft-ui) and
[`ui24r-client`](https://github.com/jonathanslenders/ui24r-client), and is tested here only
against a fake mixer. **Try it on your own Ui24R, away from a live show, before relying on it.**
Please report what you find.

Limits by design: one MIDI controller at a time, and no value range or inversion yet.
The command line modes print to a console, so on Windows use them from a debug build; the
window itself runs everywhere. Headless mode targets Linux and macOS, including the Pi.

## License

MIT, see [LICENSE](LICENSE).
