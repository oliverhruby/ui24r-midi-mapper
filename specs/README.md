# SPECS

Plain-language specs for how this app should behave. No special format - just clear
descriptions and scenarios.

- `specs/` - what the app does (the product/behavior specs). Each file is one area.

## How to read a spec

Each spec file groups related behavior under headings. Scenarios are concrete examples:

- `Scenario:` names the case.
- `Given` the starting point (when needed).
- `When` something happens.
- `Then` what should be true.

`[manual]` after a scenario name means it is verified by hand (e.g. real hardware/GUI),
not by an automated test.

## Rules

- Change behavior by updating the spec in `specs/` first, then the code and tests.
- Every non-`[manual]` scenario must have a matching `// Scenario: <name>` marker in
  a test (enforced by `tests/spec_coverage.rs`).
- Keep specs about observable behavior, not code structure.
