# Specs

This project is built spec-first. The specs in `specs/` say what the app does;
the tests prove it; the code makes the tests pass.

Layout follows the [OpenSpec](https://github.com/Fission-AI/OpenSpec) convention:
one folder per capability, each with a `spec.md` of **Requirements**, and each
requirement backed by **Scenarios** (GIVEN / WHEN / THEN).

## Changing behaviour

1. Edit the relevant `spec.md` first (add or change a Requirement and its Scenarios).
2. Write a test for each new Scenario. Put `// Scenario: <exact name>` on the line above it.
3. Make the tests pass.

`cargo test` runs `tests/spec_coverage.rs`, which fails if a Scenario has no test.
Scenarios that can only be checked by using the app end with `[manual]`.

## Capabilities

| Capability | What it covers |
|---|---|
| `mixer-protocol` | Wire format of the Ui24R WebSocket protocol |
| `mixer-connection` | Connecting, keepalive, reconnecting, mixer state |
| `midi-input` | Understanding MIDI messages, choosing a controller |
| `midi-mapping` | Turning controller moves into mixer commands, learning |
| `configuration` | Reading and writing a settings file safely |
| `profiles` | Named setups: files, names, last used, switching |
| `headless` | Running a profile with no window (`run`, `profiles`) |
| `user-interface` | What the window shows and how it behaves |
