# Security policy

## Reporting a vulnerability

Please **do not** open a public issue. Use GitHub's private reporting instead:
Security tab → **Report a vulnerability**. You'll get a reply within a week.

## What counts

- Anything that lets another machine on the network control the mixer without the oliverhruby's intent
- Code execution or file access through the settings or profile files
- Dependencies with known vulnerabilities that the app actually uses

## How the project checks

Every pull request and a weekly scan run `cargo-deny` (known advisories and licence policy),
Trivy (dependencies, leaked secrets and misconfiguration), CodeQL, and GitHub dependency review.
Dependabot opens update pull requests for Rust crates and GitHub Actions.

## Network note

The app opens a plain (unencrypted) WebSocket to the mixer, because the Ui24R does not offer
TLS on the local network. Run it on a trusted network, and don't expose the mixer's port to the internet.
