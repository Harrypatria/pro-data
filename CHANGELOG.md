# Changelog

## Unreleased — interoperability and handoff update

- Added `using-senior-data` as a portable entry/router skill for the seven core analytical skills.
- Added Claude Code, Codex, Cursor, Gemini CLI, OpenCode, and GitHub Copilot repository adapters/instructions.
- Added a safe skill-mirroring installer and black-box tests for dry-run, idempotent installation, and selective host installation.
- Added a senior-data ↔ Senior FDE interoperability guide that separates software-delivery gates from analytical validation gates.
- Expanded `prompt.md` into an implementation and finalisation brief for Claude Code in VS Code, including a CSV vertical slice, agent-skill quality, plugin compatibility, security, test, documentation, and release requirements.
- Added lowercase `readme.md` alongside canonical `README.md` for the requested filename compatibility.
- Attempted Rust formatting, Clippy, unit/integration/doc tests, and build. These remain blocked because neither `rustc` nor `cargo` is installed and DNS/network access to the Rust distribution host is unavailable. See `VALIDATION_REPORT.md`.
