# Agent guidance

- Add a file, dependency, abstraction, or configuration only for a concrete current need; prefer existing code and standard tools.
- Follow specs -> design -> implementation for non-trivial changes: update the relevant spec, then record the technical approach in `designs/`, then implement and test. For a local fix with no design impact, keep the design unchanged. Add an exact `// Scenario: <name>` test marker for every automated scenario; mark manual-only scenarios `[manual]`.
- Work on a feature branch, use Conventional Commit messages, and describe each PR's motivation, changes, spec scenarios, and verification. Do not merge until required CI and Security checks pass.
- Avoid duplicate process or architecture docs.
- Keep changes focused and readable; do not add speculative options or comments that repeat the code.
