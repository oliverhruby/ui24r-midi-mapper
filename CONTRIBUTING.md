# Contributing

This project is spec-driven. Read [`openspec/README.md`](openspec/README.md) first.

## The workflow

1. Open an issue or discuss the change if it is large.
2. Branch from `main`.
3. If behaviour changes, update the spec in `openspec/specs/` **first**, then add a test per
   scenario named `// Scenario: <name>`, then the code.
4. Open a pull request. The title must follow Conventional Commits (`feat: …`, `fix: …`).
5. All required checks must pass and one oliverhruby must approve (see `.github/CODEoliverhrubyS`).
6. Merge with squash.

## Running the checks yourself

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

Install `cargo-deny` to run the dependency policy: `cargo install cargo-deny && cargo deny check`.

## Branch protection (set once, on GitHub)

Settings → Branches → Add rule for `main`:

- Require a pull request before merging, with **1 approval** and **review from Code oliverhrubys**
- Dismiss stale approvals when new commits are pushed
- Require status checks to pass, and mark these as required:
  - `Format and lint`
  - `Test (ubuntu-latest)`, `Test (macos-latest)`, `Test (windows-latest)`
  - `Build (x86_64-unknown-linux-gnu)`, `Build (aarch64-unknown-linux-gnu)`,
    `Build (aarch64-apple-darwin)`, `Build (x86_64-apple-darwin)`, `Build (x86_64-pc-windows-msvc)`
  - `Every spec scenario has a test`
  - `Dependency policy (cargo-deny)`
  - `Trivy (vulnerabilities, secrets, misconfig)`
  - `CodeQL (Rust)`
  - `Dependency review`
  - `PR title`
- Require branches to be up to date before merging
- Block force pushes and deletions

Also enable: Settings → Code security → Dependabot alerts, Dependabot security updates,
and secret scanning with push protection. Code scanning results (Trivy, CodeQL) need GitHub
Advanced Security on private repositories; they are free on public ones.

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

## Who reviews

`.github/CODEoliverhrubyS` names the oliverhruby for every path. Replace `@oliverhruby` with your GitHub user or team
before enabling branch protection, or the review requirement can't be satisfied.
