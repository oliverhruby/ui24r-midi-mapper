# Agent guidance

- Add a file, dependency, abstraction, or configuration only for a concrete current need; prefer existing code and standard tools.
- Follow specs-first: update `specs/<capability>.md` before implementing behavior, and add an exact `// Scenario: <name>` test marker for every automated scenario. Mark manual-only scenarios `[manual]`.
- Work on a feature branch, use Conventional Commit messages, and describe each PR's motivation, changes, spec scenarios, and verification. Do not merge until required CI and Security checks pass.
- Avoid duplicate process or architecture docs.
- Keep changes focused and readable; do not add speculative options or comments that repeat the code.
