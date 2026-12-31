# Contributing

Behavior changes start with the relevant spec in [`specs/`](specs/). Read
[`specs/README.md`](specs/README.md) for the scenario and test conventions.

## Changes and pull requests

1. Start a branch from `main`, named for the work (for example `feat/system-tray` or
   `fix/reconnect`).
2. For behavior changes, define observable behavior in the relevant spec first. For
   non-trivial changes, record the technical approach in
   [`designs/architecture.md`](designs/architecture.md) before implementation; add a
   separate design note only for a substantial, distinct technical design. For a local fix
   with no design impact, leave the design unchanged. Then add matching scenario tests and
   implement the behavior.
3. Use Conventional Commit messages, such as `feat: add tray controls` or
   `fix(midi): reconnect after unplug`.
4. Describe the reason and changes in the PR. Link the affected specs, summarize the tests
   and checks run, and report manual UI or hardware checks.
5. Merge only after required CI and Security checks pass and the required review is approved.
   The squash commit uses the Conventional Commit PR title.

## Checks

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

Run `cargo deny check` for dependency policy checks; install it with
`cargo install cargo-deny --locked` if needed.

## Releasing

1. Update `version` in `Cargo.toml` (and move the notes you want into the release) in a pull request.
2. Merge it, then tag the merge commit:
   ```sh
   git tag v0.2.0 && git push origin v0.2.0
   ```
3. The **Release** workflow checks the tag matches `Cargo.toml`, runs the tests on all three
   systems, builds five targets (Linux x64 and arm64 for the Raspberry Pi, macOS Intel and Apple
   silicon, Windows x64), and publishes a GitHub Release with `SHA256SUMS` and build provenance.
   Tags with a `-` (such as `v0.2.0-rc1`) are marked as pre-releases.

Verify a download: `gh attestation verify <file> --repo <oliverhruby>/ui24r-midi-mapper`
